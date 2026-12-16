# frozen_string_literal: true

module Todo
  class GUI
    # 할 일 목록. 묶음 제목과 줄을 그리고, 고르기·마우스·키보드를 처리한다.
    class TaskList < Surface
      ROW = 50
      ROW_WITH_NOTE = 66
      HEADER = 40
      BOTTOM = 76 # 알림 띠가 마지막 줄을 가리지 않게 비워 두는 높이

      Row = Struct.new(:task, :y, :height)

      attr_reader :frame, :selected

      # actions: toggle, edit, remove, menu에 할 일 번호(들)를 넘긴다.
      def initialize(parent, actions)
        @frame = Tk::Tile::Frame.new(parent)
        super(@frame, background: Theme::SHEET, takefocus: 1)
        @actions = actions
        @rows = []
        @selected = []
        @cursor = nil
        @scroll = Tk::Tile::Scrollbar.new(@frame, style: "Slim.Vertical.TScrollbar", command: proc { |*args| @canvas.yview(*args) })
        @canvas.yscrollcommand { |first, last| scrolled(first, last) }
        TkGrid.columnconfigure(@frame, 0, weight: 1)
        TkGrid.rowconfigure(@frame, 0, weight: 1)
        TkGrid.columnconfigure(@frame, 1, minsize: px(8)) # 막대가 나타나도 줄 폭이 흔들리지 않게 한다.
        @canvas.grid(row: 0, column: 0, sticky: "nsew")
        bind_events
      end

      def render(groups, empty:)
        @groups = groups
        @empty = empty
        ids = groups.values.flatten.map(&:id)
        @selected &= ids
        @cursor = nil unless ids.include?(@cursor)
        redraw
      end

      def select(ids)
        @selected = ids
        @cursor = ids.last
        paint_selection
      end

      def see(id)
        row = @rows.find { |item| item.task.id == id }
        return unless row

        top = @canvas.canvasy(0)
        view = TkWinfo.height(@canvas)
        if row.y < top
          scroll_to(row.y - px(HEADER))
        elsif row.y + row.height > top + view - px(BOTTOM)
          scroll_to(row.y + row.height + px(BOTTOM) - view)
        end
      end

      # 줄의 체크 동그라미 가운데 좌표(창 기준)
      def check_position(id)
        row = @rows.find { |item| item.task.id == id }
        [px(28), row.y + row.height / 2 - @canvas.canvasy(0).to_i]
      end

      def wheel(delta)
        @canvas.yview_scroll(-delta / 40, "units") if @scrollable
      end

      def press(x, y, mode = nil)
        @canvas.focus
        row = row_at(y)
        return select([]) unless row

        case part_at(row, x)
        when :check then @actions[:toggle].call([row.task.id])
        when :edit then @actions[:edit].call(row.task.id)
        when :remove then @actions[:remove].call([row.task.id])
        else pick(row.task.id, mode)
        end
      end

      private

      def bind_events
        @canvas.configure(yscrollincrement: px(16))
        @canvas.bind("Configure") { redraw if @groups }
        @canvas.bind("Control-ButtonRelease-1", proc { |x, y| press(x, y, :add) }, "%x %y")
        @canvas.bind("Shift-ButtonRelease-1", proc { |x, y| press(x, y, :range) }, "%x %y")
        @canvas.bind("Double-ButtonPress-1", proc { |x, y| double_press(x, y) }, "%x %y")
        @canvas.bind("ButtonPress-3", proc { |x, y, rx, ry| context(x, y, rx, ry) }, "%x %y %X %Y")
        { "Up" => -1, "Down" => 1 }.each do |key, step|
          @canvas.bind(key) { move(step) }
          @canvas.bind("Shift-#{key}") { move(step, :range) }
        end
        @canvas.bind("Control-a") { select(@rows.map { |row| row.task.id }) }
        @canvas.bind("space") { @actions[:toggle].call(@selected) }
        @canvas.bind("Return") { @actions[:edit].call(@cursor) if @cursor }
        @canvas.bind("Delete") { @actions[:remove].call(@selected) }
      end

      # ---- 그리기 ----

      def redraw
        clear
        @rows = []
        @over = nil
        @width = TkWinfo.width(@canvas)
        y = px(4)
        @groups.each do |name, tasks|
          text(px(18), y + px(22), Todo.t(:"group_#{name}"), font: :small_strong, fill: name == :late ? Theme::DANGER : Theme::SOFT)
          y += px(HEADER)
          tasks.each { |task| y += draw_row(task, y) }
          y += px(8)
        end
        draw_empty if @rows.empty?
        height = [y + px(BOTTOM), TkWinfo.height(@canvas)].max
        @canvas.scrollregion([0, 0, @width, @rows.empty? ? TkWinfo.height(@canvas) : height])
        paint_selection
      end

      def draw_row(task, y)
        height = px(task.note.empty? ? ROW : ROW_WITH_NOTE)
        tag = "row#{task.id}"
        band(0, y, @width - px(10), height, fill: Theme::WASH, tags: "over-#{tag}", state: "hidden")
        band(0, y, @width - px(10), height, fill: Theme::ACCENT_WASH, tags: "pick-#{tag}", state: "hidden")
        middle = y + height / 2
        draw_check(task, middle)
        right = draw_badges(task, middle)
        icon(right - px(50), middle, :edit, font: :icon, fill: Theme::SOFT, tags: "tool-#{tag}", state: "hidden")
        icon(right - px(18), middle, :trash, font: :icon, fill: Theme::SOFT, tags: "tool-#{tag}", state: "hidden")
        draw_words(task, middle, right - px(76) - px(54))
        @rows << Row.new(task, y, height)
        @tools ||= {}
        @tools[task.id] = right
        height
      end

      def draw_check(task, middle)
        size = px(22)
        color = task.overdue? ? Theme::DANGER : Theme::LINE_STRONG
        picture = task.done ? Paint.full_check(size, Theme::ACCENT, Theme::SHEET) : Paint.empty_check(size, color, Theme::SHEET)
        image(px(28), middle, picture)
      end

      def draw_words(task, middle, width)
        font = if task.done then :done else (task.priority == "high" ? :strong : :body) end
        offset = task.note.empty? ? 0 : px(10)
        text(px(54), middle - offset, Theme.ellipsize(font, task.title, width), font: font,
             fill: task.done ? Theme::FAINT : Theme::INK)
        return if task.note.empty?

        note = Theme.ellipsize(:small, task.note.split.join(" "), width)
        text(px(54), middle + px(13), note, font: :small, fill: task.done ? Theme::FAINT : Theme::SOFT)
      end

      # 오른쪽 끝에서부터 마감일, 우선순위를 놓고 남은 자리의 오른쪽 끝을 돌려준다.
      def draw_badges(task, middle)
        right = @width - px(22)
        color, wash = due_colors(task)
        right = badge(right, middle, Due.label(task.due_date), color, wash) if task.due
        return right if task.done

        case task.priority
        when "high" then badge(right, middle, Todo.t(:high), Theme::GOLD, Theme::GOLD_WASH)
        when "low" then badge(right, middle, Todo.t(:low), Theme::FAINT, nil)
        else right
        end
      end

      def due_colors(task)
        if task.done then [Theme::FAINT, nil]
        elsif task.overdue? then [Theme::DANGER, Theme::DANGER_WASH]
        elsif task.due_date == Date.today then [Theme::ACCENT, Theme::ACCENT_WASH]
        else [Theme::SOFT, nil]
        end
      end

      def badge(right, middle, label, color, wash)
        width = Theme.measure(:small_strong, label) + px(20)
        height = px(24)
        band(right - width, middle - height / 2, width, height, fill: wash, radius: 12) if wash
        text(right - width / 2, middle, label, font: wash ? :small_strong : :small, fill: color, anchor: "center")
        right - width - px(6)
      end

      def draw_empty
        x, y = @width / 2, TkWinfo.height(@canvas) / 2 - px(30)
        size = px(64)
        image(x, y - px(34), Paint.full_check(size, Theme::ACCENT_WASH, Theme::ACCENT))
        title, detail = @empty
        text(x, y + px(24), title, font: :strong, anchor: "center")
        text(x, y + px(50), detail, font: :small, fill: Theme::SOFT, anchor: "center")
      end

      def paint_selection
        @rows.each do |row|
          id = row.task.id
          show("pick-row#{id}", @selected.include?(id))
          show("tool-row#{id}", @over == id || @selected == [id])
        end
      end

      # ---- 마우스와 키보드 ----

      def hover(x, y)
        row = y.negative? ? nil : row_at(y)
        id = row&.task&.id
        if id != @over
          show("over-row#{@over}", false) if @over
          show("over-row#{id}", true) if id
          @over = id
          paint_selection
        end
        @canvas.cursor(row && part_at(row, x) != :body ? "hand2" : "")
      end

      def row_at(y)
        y = @canvas.canvasy(y)
        @rows.find { |row| y >= row.y && y < row.y + row.height }
      end

      def part_at(row, x)
        from_tools = @tools[row.task.id] - x
        if x < px(50) then :check
        elsif from_tools.between?(px(2), px(33)) then :remove
        elsif from_tools.between?(px(34), px(66)) then :edit
        else :body
        end
      end

      def pick(id, mode)
        case mode
        when :add then select(@selected.include?(id) ? @selected - [id] : @selected + [id])
        when :range then extend_to(id)
        else select([id])
        end
      end

      def extend_to(id)
        ids = @rows.map { |row| row.task.id }
        from, to = ids.index(@selected.first || id), ids.index(id)
        range = ids[[from, to].min..[from, to].max]
        select(from > to ? range.reverse : range) # 처음 고른 줄이 늘 기준으로 남는다.
      end

      def move(step, mode = nil)
        return if @rows.empty?

        ids = @rows.map { |row| row.task.id }
        index = @cursor ? (ids.index(@cursor) + step).clamp(0, ids.size - 1) : 0
        pick(ids[index], mode)
        see(ids[index])
      end

      def double_press(x, y)
        row = row_at(y)
        @actions[:edit].call(row.task.id) if row && part_at(row, x) == :body
      end

      def context(x, y, root_x, root_y)
        row = row_at(y)
        return unless row

        select([row.task.id]) unless @selected.include?(row.task.id)
        @actions[:menu].call(@selected, root_x, root_y)
      end

      def scroll_to(y)
        _, _, _, bottom = @canvas.scrollregion.map(&:to_f)
        @canvas.yview_moveto([y, 0].max / bottom)
      end

      # 다 보이면 스크롤 막대를 숨긴다.
      def scrolled(first, last)
        first, last = first.to_f, last.to_f
        @scrollable = first.positive? || last < 1
        @scroll.set(first, last)
        @scrollable ? @scroll.grid(row: 0, column: 1, sticky: "ns") : @scroll.grid_remove
      end
    end
  end
end
