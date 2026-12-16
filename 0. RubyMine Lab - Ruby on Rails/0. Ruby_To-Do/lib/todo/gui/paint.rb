# frozen_string_literal: true

require "zlib"

module Todo
  class GUI
    # Tk의 도형은 가장자리가 계단져 보인다. 그래서 모서리를 부드럽게 계산한 PNG를 직접 만들어 쓴다.
    # 같은 그림은 한 번만 만들고 다시 쓴다.
    module Paint
      CLEAR = [0, 0, 0, 0.0].freeze

      @cache = {}

      module_function

      # 둥근 상자. stretch를 주면 가운데 픽셀을 그만큼 되풀이해, 모서리 계산은 그대로 두고 크기만 키운다.
      def box(width, height, radius:, fill:, border: fill, line: 1, stretch: 0)
        cached(:box, width, height, radius, fill, border, line, stretch) do
          inner, outer = rgb(fill), rgb(border)
          png(width, height, stretch: stretch) do |x, y|
            edge = box_distance(x - width / 2.0, y - height / 2.0, width / 2.0, height / 2.0, radius)
            mix(outer, inner, cover(edge + line)) + [cover(edge)]
          end
        end
      end

      # 줄 배경의 왼쪽/오른쪽 끝. 가운데는 사각형으로 채운다.
      def cap(side, height, radius:, fill:)
        cached(:cap, side, height, radius, fill) do
          color = rgb(fill)
          png(radius, height) do |x, y|
            x = radius - x if side == :right
            color + [cover(box_distance(x - radius * 2, y - height / 2.0, radius * 2, height / 2.0, radius))]
          end
        end
      end

      def empty_check(size, color, fill)
        cached(:empty_check, size, color, fill) do
          line, inside = rgb(color), rgb(fill)
          png(size, size) do |x, y|
            edge = Math.hypot(x - size / 2.0, y - size / 2.0) - size / 2.0 + 0.5
            mix(line, inside, cover(edge + size * 0.065)) + [cover(edge)]
          end
        end
      end

      def full_check(size, color, mark)
        cached(:full_check, size, color, mark) do
          disc, stroke = rgb(color), rgb(mark)
          a, b, c = [[0.29, 0.52], [0.44, 0.67], [0.72, 0.36]].map { |px, py| [px * size, py * size] }
          png(size, size) do |x, y|
            edge = Math.hypot(x - size / 2.0, y - size / 2.0) - size / 2.0 + 0.5
            tick = [segment_distance(x, y, a, b), segment_distance(x, y, b, c)].min - size * 0.052
            mix(disc, stroke, cover(tick)) + [cover(edge)]
          end
        end
      end

      # 진행률 고리. 12시 방향에서 시작해 끝이 둥글다.
      def ring(size, thickness, percent, color:, track:)
        cached(:ring, size, thickness, percent, color, track) do
          fore, back = rgb(color), rgb(track)
          radius = (size - thickness) / 2.0 - 0.5
          turn = 2 * Math::PI * percent / 100.0
          ends = [0, turn].map { |angle| [radius * Math.sin(angle), -radius * Math.cos(angle)] }
          png(size, size) do |x, y|
            dx, dy = x - size / 2.0, y - size / 2.0
            band = (Math.hypot(dx, dy) - radius).abs - thickness / 2.0
            angle = Math.atan2(dx, -dy) % (2 * Math::PI)
            arc = angle <= turn ? band : ends.map { |ex, ey| Math.hypot(dx - ex, dy - ey) }.min - thickness / 2.0
            mix(back, fore, percent.zero? ? 0 : cover(arc)) + [cover(band)]
          end
        end
      end

      def calendar(size, color)
        cached(:calendar, size, color) do
          ink = rgb(color)
          line = size / 11.0
          png(size, size) do |x, y|
            edge = box_distance(x - size / 2.0, y - size * 0.54, size * 0.42, size * 0.4, size * 0.14)
            frame = [cover(edge), 1 - cover(edge + line)].min
            rule = edge.negative? ? cover((y - size * 0.38).abs - line / 2) : 0
            pegs = [0.32, 0.68].map { |at| cover(segment_distance(x, y, [size * at, size * 0.08], [size * at, size * 0.2]) - line / 2) }
            ink + [[frame, rule, *pegs].max]
          end
        end
      end

      # ---- 계산 ----

      def cached(*key)
        @cache[key] ||= TkPhotoImage.new(format: "png", data: [yield].pack("m0"))
      end

      # 픽셀 가운데 좌표를 넘기고 [빨강, 초록, 파랑, 불투명도]를 받는다.
      def png(width, height, stretch: 0)
        rows = Array.new(height) do |y|
          pixels = Array.new(width) do |x|
            r, g, b, a = yield(x + 0.5, y + 0.5)
            [r.round, g.round, b.round, (a * 255).round].pack("C4")
          end
          "\0".b + widen(pixels, stretch).join
        end
        rows = widen(rows, stretch)
        header = [width + stretch, height + stretch, 8, 6, 0, 0, 0].pack("NNC5")
        "\x89PNG\r\n\x1A\n".b + chunk("IHDR", header) + chunk("IDAT", Zlib.deflate(rows.join)) + chunk("IEND", "")
      end

      def widen(items, count)
        middle = items.size / 2
        items[0...middle] + [items[middle]] * count + items[middle..]
      end

      def chunk(type, data)
        [data.bytesize].pack("N") + type.b + data.b + [Zlib.crc32(type.b + data.b)].pack("N")
      end

      def rgb(hex)
        hex.delete("#").scan(/../).map { |pair| pair.to_i(16) }
      end

      def mix(from, to, ratio)
        from.zip(to).map { |a, b| a + (b - a) * ratio }
      end

      # 경계까지의 거리를 그 픽셀이 덮인 비율로 바꾼다.
      def cover(distance)
        (0.5 - distance).clamp(0.0, 1.0)
      end

      def box_distance(x, y, half_width, half_height, radius)
        dx = x.abs - half_width + radius
        dy = y.abs - half_height + radius
        Math.hypot([dx, 0].max, [dy, 0].max) + [[dx, dy].max, 0].min - radius
      end

      def segment_distance(x, y, from, to)
        vx, vy = to[0] - from[0], to[1] - from[1]
        along = (((x - from[0]) * vx + (y - from[1]) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0)
        Math.hypot(x - from[0] - vx * along, y - from[1] - vy * along)
      end
    end
  end
end
