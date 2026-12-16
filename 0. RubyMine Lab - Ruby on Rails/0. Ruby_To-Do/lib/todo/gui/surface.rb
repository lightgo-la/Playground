# frozen_string_literal: true

module Todo
  class GUI
    # 직접 그리는 화면(캔버스). 그리기와, 누를 수 있는 영역(zone) 처리를 맡는다.
    class Surface
      Zone = Struct.new(:x, :y, :width, :height, :action, :hover) do
        def cover?(px, py)
          px.between?(x, x + width) && py.between?(y, y + height)
        end
      end

      attr_reader :canvas, :zones

      def initialize(parent, background:, **options)
        @canvas = TkCanvas.new(parent, background: background, highlightthickness: 0, borderwidth: 0, **options)
        @background = background
        @zones = []
        @hot = nil
        @canvas.bind("Motion", proc { |x, y| hover(x, y) }, "%x %y")
        @canvas.bind("Leave") { hover(-1, -1) }
        @canvas.bind("ButtonRelease-1", proc { |x, y| press(x, y) }, "%x %y")
      end

      def press(x, y)
        zone_at(x, y)&.action&.call
      end

      private

      def px(size) = Theme.px(size)

      def clear
        Tk.tk_call(@canvas.path, "delete", "all")
        @zones = []
        @hot = nil
      end

      # 영역에 마우스가 들어오면 hover 태그가 붙은 그림만 보인다.
      def zone(x, y, width, height, hover: nil, &action)
        @zones << Zone.new(x, y, width, height, action, hover)
      end

      def zone_at(x, y)
        @zones.find { |zone| zone.cover?(x, y) }
      end

      def hover(x, y)
        zone = zone_at(x, y)
        return if zone.equal?(@hot)

        show(@hot.hover, false) if @hot&.hover
        show(zone.hover, true) if zone&.hover
        @canvas.cursor(zone ? "hand2" : "")
        @hot = zone
      end

      def show(tag, visible)
        Tk.tk_call(@canvas.path, "itemconfigure", tag, "-state", visible ? "normal" : "hidden")
      end

      def text(x, y, string, font: :body, fill: Theme::INK, anchor: "w", **options)
        draw("text", x, y, text: string, font: Theme.font(font), fill: fill, anchor: anchor, **options)
      end

      def icon(x, y, name, font: :icon, **options)
        text(x, y, Theme::ICONS.fetch(name), font: font, anchor: "center", **options)
      end

      def image(x, y, picture, anchor: "center", **options)
        draw("image", x, y, image: picture.path, anchor: anchor, **options)
      end

      # 폭이 자유로운 둥근 띠: 양 끝 그림 + 가운데 사각형
      def band(x, y, width, height, fill:, radius: 10, **options)
        radius = [px(radius), height / 2].min
        image(x, y, Paint.cap(:left, height, radius: radius, fill: fill), anchor: "nw", **options)
        image(x + width - radius, y, Paint.cap(:right, height, radius: radius, fill: fill), anchor: "nw", **options)
        draw("rectangle", x + radius, y, x + width - radius, y + height, fill: fill, width: 0, **options)
      end

      def draw(type, *coords, **options)
        Tk.tk_call(@canvas.path, "create", type, *coords, *options.flat_map { |key, value| ["-#{key}", value] })
      end
    end
  end
end
