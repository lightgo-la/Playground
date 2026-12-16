# frozen_string_literal: true

module Todo
  class GUI
    # 왼쪽: 오늘 날짜, 목록 고르기, 진행률
    class Sidebar < Surface
      WIDTH = 224

      # on_language는 고른 언어 코드("ko", "en")를 받는다.
      def initialize(parent, on_filter:, on_clear:, on_language:)
        super(parent, background: Theme::DESK, width: px(WIDTH))
        @on_filter = on_filter
        @on_clear = on_clear
        @on_language = on_language
        @canvas.bind("Configure") { render(**@shown) if @shown }
      end

      def render(filter:, counts:, percent:)
        @shown = { filter: filter, counts: counts, percent: percent }
        clear
        date
        Listing::FILTERS.each_with_index do |name, index|
          item(name, Todo.t(:"filter_#{name}"), counts[name], index, name == filter)
        end
        progress(counts, percent)
        languages
      end

      private

      def date
        today = Date.today
        text(px(24), px(48), today.day.to_s, font: :numeral)
        x = px(24) + Theme.measure(:numeral, today.day.to_s) + px(12)
        text(x, px(40), Lang.month(today), font: :strong)
        text(x, px(62), Lang.weekday(today), font: :small, fill: Theme::SOFT)
      end

      def item(name, label, count, index, selected)
        x, y, width, height = px(12), px(108) + index * px(44), px(WIDTH - 24), px(40)
        hover = "hover-#{name}"
        if selected
          band(x, y, width, height, fill: Theme::SHEET)
        else
          band(x, y, width, height, fill: Theme::DESK_HOVER, tags: hover, state: "hidden")
        end
        middle = y + height / 2
        color = selected ? Theme::ACCENT : Theme::SOFT
        icon(x + px(22), middle, name, fill: color)
        text(x + px(44), middle, label, font: selected ? :strong : :body, fill: selected ? Theme::INK : Theme::SOFT)
        text(x + width - px(14), middle, count.to_s, font: :small_strong, fill: color, anchor: "e") if count.positive?
        zone(x, y, width, height, hover: hover) { @on_filter.call(name) }
      end

      def progress(counts, percent)
        return if counts[:all].zero?

        bottom = TkWinfo.height(@canvas)
        size = px(64)
        y = bottom - px(96)
        image(px(24) + size / 2, y, Paint.ring(size, px(6), percent, color: Theme::ACCENT, track: "#d5dbd6"))
        text(px(24) + size / 2, y, percent.to_s, font: :percent, anchor: "center")
        x = px(24) + size + px(14)
        text(x, y - px(11), Todo.t(:progress, count: counts[:all], done: counts[:done]), font: :small_strong)
        clear_button(x, y + px(13)) if counts[:done].positive?
      end

      def clear_button(x, y)
        link(x, y, Todo.t(:clear_done), "hover-clear") { @on_clear.call }
      end

      # 맨 아래 "한국어  English". 지금 쓰는 언어는 진하게 보이고 누를 수 없다.
      def languages
        x, y = px(24), TkWinfo.height(@canvas) - px(28)
        Lang::NAMES.each do |code, name|
          if code == Lang.current
            text(x, y, name, font: :small_strong, fill: Theme::ACCENT)
            x += Theme.measure(:small_strong, name)
          else
            x += link(x, y, name, "hover-#{code}") { @on_language.call(code) }
          end
          x += px(16)
        end
      end

      # 마우스를 올리면 밑줄이 생기는 글. 글의 폭을 돌려준다.
      def link(x, y, label, hover, &action)
        width = Theme.measure(:small, label)
        text(x, y, label, font: :small, fill: Theme::SOFT)
        draw("line", x, y + px(9), x + width, y + px(9), fill: Theme::SOFT, tags: hover, state: "hidden")
        zone(x - px(4), y - px(12), width + px(8), px(24), hover: hover, &action)
        width
      end
    end
  end
end
