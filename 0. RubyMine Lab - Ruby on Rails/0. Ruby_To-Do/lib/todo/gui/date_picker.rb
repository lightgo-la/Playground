# frozen_string_literal: true

module Todo
  class GUI
    # 마감일 단추. 누르면 아래에 달력이 펼쳐진다.
    class DateButton
      attr_reader :widget, :date, :popup

      def initialize(parent)
        @widget = Tk::Tile::Button.new(parent, style: "Quiet.TButton", compound: "left",
                                               image: Paint.calendar(Theme.px(16), Theme::SOFT), command: proc { open })
        self.date = nil
      end

      def date=(date)
        @date = date
        @widget.text("  #{date ? Due.label(date) : Todo.t(:no_due)}")
      end

      def open
        @popup = DatePicker.new(@widget, @date) { |date| self.date = date }
      end
    end

    # 달력 창. 바깥을 누르거나 Esc를 누르면 닫힌다.
    class DatePicker < Surface
      CELL = 38
      PAD = 16
      QUICK = { today: 0, tomorrow: 1, in_a_week: 7 }.freeze

      attr_reader :window

      def initialize(anchor, date, &on_choose)
        @on_choose = on_choose
        @chosen = date
        @cursor = date || Date.today
        @owner = anchor.winfo_toplevel
        @window = TkToplevel.new(anchor, background: Theme::LINE)
        @window.withdraw
        @window.overrideredirect(true)
        @wide = px(CELL) * 7 + px(PAD) * 2
        @tall = px(CELL) * 6 + px(PAD) * 2 + px(126)
        super(@window, background: Theme::SHEET, width: @wide, height: @tall)
        @canvas.pack(padx: 1, pady: 1)
        render
        place(anchor)
        bind_keys
      end

      def choose(date)
        close
        @on_choose.call(date)
      end

      def close
        @window.grab("release")
        @window.destroy
        @owner.grab if @owner.path != Tk.root.path # 수정 창 위에서 열렸으면 입력을 그 창에 돌려준다.
        @owner.focus
      end

      private

      def render
        clear
        header
        days
        quick
      end

      def header
        y = px(PAD + 16)
        text(px(PAD + 10), y, Lang.year_month(@cursor), font: :strong)
        [[:left, -1, 54], [:right, 1, 18]].each do |name, step, offset|
          x = @wide - px(PAD + offset)
          band(x - px(16), y - px(16), px(32), px(32), fill: Theme::WASH, tags: "hover-#{name}", state: "hidden")
          icon(x, y, name, font: :icon_small, fill: Theme::SOFT)
          zone(x - px(16), y - px(16), px(32), px(32), hover: "hover-#{name}") { turn(step) }
        end
        Lang.weekdays.each_with_index do |name, index|
          text(column(index), px(PAD + 52), name, font: :small, anchor: "center", fill: Theme::FAINT)
        end
      end

      def days
        first = Date.new(@cursor.year, @cursor.month, 1)
        start = first - first.wday
        42.times { |index| day(start + index, column(index % 7), px(PAD + 84) + index / 7 * px(CELL)) }
      end

      def day(date, x, y)
        size = px(34)
        corner = [x - size / 2, y - size / 2]
        hover = "hover-#{date}"
        image(x, y, Paint.box(size, size, radius: size / 2, fill: Theme::WASH), tags: hover, state: "hidden")
        if date == @chosen
          image(x, y, Paint.box(size, size, radius: size / 2, fill: Theme::ACCENT))
        elsif date == @cursor
          image(x, y, Paint.box(size, size, radius: size / 2, fill: Theme::SHEET, border: Theme::ACCENT))
        end
        text(x, y, date.day.to_s, font: date == Date.today ? :small_strong : :small, anchor: "center", fill: day_color(date))
        zone(*corner, size, size, hover: date == @chosen ? nil : hover) { choose(date) }
      end

      def day_color(date)
        if date == @chosen then Theme::SHEET
        elsif date == Date.today then Theme::ACCENT
        elsif date.month != @cursor.month || date < Date.today then Theme::LINE_STRONG
        else Theme::INK
        end
      end

      def quick
        y = @tall - px(PAD + 12)
        draw("line", px(PAD), y - px(26), @wide - px(PAD), y - px(26), fill: Theme::LINE)
        x = px(PAD)
        choices = QUICK.transform_values { |days| Date.today + days }.merge(clear_due: nil)
        choices.each_with_index do |(key, date), index|
          label = Todo.t(key)
          width = Theme.measure(:small_strong, label) + px(16)
          band(x, y - px(15), width, px(30), fill: Theme::ACCENT_WASH, tags: "hover-quick#{index}", state: "hidden", radius: 8)
          text(x + width / 2, y, label, font: :small_strong, anchor: "center", fill: date ? Theme::ACCENT : Theme::SOFT)
          zone(x, y - px(15), width, px(30), hover: "hover-quick#{index}") { choose(date) }
          x += width + px(2)
        end
      end

      def column(index)
        px(PAD) + px(CELL) * index + px(CELL) / 2
      end

      def turn(months)
        @cursor = @cursor >> months
        render
      end

      def step(days)
        @cursor += days
        render
      end

      # 단추 바로 아래에 펴되, 화면 밖으로 나가면 위로 편다.
      def place(anchor)
        x = TkWinfo.rootx(anchor)
        y = TkWinfo.rooty(anchor) + TkWinfo.height(anchor) + px(6)
        y = TkWinfo.rooty(anchor) - @tall - px(6) if y + @tall > TkWinfo.screenheight(anchor)
        @window.geometry(format("%+d%+d", x, y))
        Theme.round_corners(@window)
        @window.deiconify
        @window.raise
        Tk.update # 보이는 창이어야 grab할 수 있다.
        @window.grab
        @canvas.focus(true)
      end

      def bind_keys
        { "Left" => -1, "Right" => 1, "Up" => -7, "Down" => 7 }.each { |key, days| @canvas.bind(key) { step(days) } }
        @canvas.bind("Prior") { turn(-1) }
        @canvas.bind("Next") { turn(1) }
        @canvas.bind("Return") { choose(@cursor) }
        @canvas.bind("Escape") { close }
        # grab 중에는 창 바깥 클릭도 이 창으로 온다.
        @window.bind("ButtonPress-1", proc { |x, y| close if outside?(x, y) }, "%X %Y")
      end

      def outside?(root_x, root_y)
        left, top = TkWinfo.rootx(@window), TkWinfo.rooty(@window)
        !root_x.between?(left, left + @wide + 2) || !root_y.between?(top, top + @tall + 2)
      end
    end
  end
end
