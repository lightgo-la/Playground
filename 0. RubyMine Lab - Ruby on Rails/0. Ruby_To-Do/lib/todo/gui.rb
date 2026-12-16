# frozen_string_literal: true

require_relative "../todo"
require_relative "listing"
require_relative "gui/theme"
require_relative "gui/surface"
require_relative "gui/form"
require_relative "gui/date_picker"
require_relative "gui/sidebar"
require_relative "gui/composer"
require_relative "gui/task_list"
require_relative "gui/toast"
require_relative "gui/edit_dialog"

module Todo
  # Tk로 만든 창. 저장은 Store, 보여 줄 순서는 Listing이 맡고,
  # 여기서는 화면 부품(gui/ 아래)을 조립하고 동작을 연결한다.
  class GUI
    POLL_MS = 1000

    attr_reader :root, :composer, :list, :sidebar, :toast, :query, :filter, :dialog

    def initialize(store)
      @store = store
      @tasks = []
      @undo = nil
      @filter = :all
      build
      reload
      @composer.entry.focus
    end

    def run
      poll
      Tk.mainloop
    end

    # ---- 동작 ----

    def add
      act do
        task = @store.add(@composer.title.to_s, **@composer.attributes)
        @composer.reset
        reveal(task)
        done_message(:added, [task]) { @store.remove([task.id]) }
      end
      @composer.entry.focus
    end

    # 고른 일이 모두 끝났으면 되돌리고, 아니면 완료로 바꾼다.
    def toggle(ids)
      return if ids.empty?

      act do
        tasks = @store.find(ids)
        finish = !tasks.all?(&:done)
        changed = tasks.reject { |task| task.done == finish }
        @store.complete(changed.map(&:id), done: finish)
        done_message(finish ? :completed : :reopened, changed) do
          @store.complete(changed.map(&:id), done: !finish)
        end
      end
    end

    def remove(ids)
      return if ids.empty?

      act do
        removed = @store.remove(ids)
        done_message(:removed, removed) { @store.restore(removed) }
      end
    end

    def clear_done
      remove(@tasks.select(&:done).map(&:id))
    end

    def edit(id)
      act do
        before = @store.find([id]).first
        @dialog = EditDialog.new(@root, before) do |attributes|
          task = @store.update(id, **attributes)
          done_message(:updated, [task]) do
            @store.update(id, title: before.title, priority: before.priority, due: before.due_date, note: before.note)
          end
          reload
        end
      end
    end

    def undo
      action, @undo = @undo, nil
      return unless action

      act do
        action.call
        @toast.show_message(Todo.t(:undone))
      end
    end

    def filter=(name)
      @filter = name
      reload
    end

    # 언어를 바꾸고 저장한 뒤, 쓰던 내용은 그대로 두고 화면 부품만 새로 만든다.
    def language=(code)
      Lang.use(code)
      draft = [@composer.title.to_s, @composer.priority.to_s, @composer.due.date]
      search = @query.to_s
      @toast.hide
      @parts.each(&:destroy)
      build_parts
      @composer.title.value, @composer.priority.value, @composer.due.date = draft
      @query.value = search
      reload
      @composer.entry.focus
    rescue Error => e
      @toast.show_message(e.message, error: true)
    end

    def reload
      @stamp = file_stamp
      begin
        @tasks = @store.all
      rescue Error => e
        @tasks = []
        @toast.show_message(e.message, error: true)
      end
      render
    end

    private

    # 저장 오류를 알림으로 보여 주고, 끝나면 항상 파일 기준으로 다시 그린다.
    def act
      yield
    rescue Error => e
      @toast.show_message(e.message, error: true)
    ensure
      reload
    end

    def done_message(key, tasks, &undo)
      @undo = undo
      what = tasks.size == 1 ? tasks.first.title : Todo.t(:several, count: tasks.size)
      @toast.show_message(Todo.t(key, what: what), undo: true)
    end

    # 방금 추가한 일이 필터나 검색에 가려지지 않게 하고, 그 줄을 골라 보여 준다.
    def reveal(task)
      if Listing.new([task]).rows(filter: @filter, query: @query.to_s).empty?
        @filter = :all
        @query.value = ""
      end
      reload
      @list.select([task.id])
      @list.see(task.id)
    end

    # CLI에서 파일을 바꾸거나 자정이 지나면 창에도 반영한다.
    def poll
      reload if file_stamp != @stamp || @day != Date.today
      Tk.after(POLL_MS) { poll }
    end

    def file_stamp
      stat = File.stat(@store.path)
      [stat.mtime, stat.size]
    rescue SystemCallError
      nil
    end

    def render
      @day = Date.today
      listing = Listing.new(@tasks, today: @day)
      @heading.value = Todo.t(:"title_#{@filter}")
      @subtitle.value = subtitle(listing.counts)
      @sidebar.render(filter: @filter, counts: listing.counts, percent: listing.percent_done)
      @list.render(listing.groups(filter: @filter, query: @query.to_s), empty: empty_text)
    end

    def subtitle(counts)
      return "" if @tasks.empty?
      return Todo.t(:all_finished) if counts[:pending].zero?

      late = @tasks.count { |task| task.overdue?(@day) }
      Todo.t(late.positive? ? :remaining_late : :remaining, count: counts[:pending], late: late)
    end

    def empty_text
      key =
        if !@query.to_s.strip.empty? then :empty_search
        elsif @tasks.empty? then :empty_all
        elsif @filter == :done then :empty_done
        else :empty_left
        end
      [Todo.t(key), Todo.t(:"#{key}_hint")]
    end

    # ---- 화면 배치 ----

    def build
      Theme.apply
      @root = Tk.root
      @root.background(Theme::DESK)
      @root.iconphoto_default(Paint.full_check(32, Theme::ACCENT, Theme::SHEET))
      @root.geometry("#{Theme.px(1040)}x#{Theme.px(740)}")
      @root.minsize(Theme.px(860), Theme.px(560))
      Theme.blend_title_bar(@root, Theme::DESK)
      build_parts
    end

    # 글이 들어가는 부품. 언어를 바꾸면 통째로 다시 만든다.
    def build_parts
      @root.title(Todo.t(:app))
      @query = TkVariable.new("")
      @sidebar = Sidebar.new(@root, on_filter: proc { |name| self.filter = name }, on_clear: proc { clear_done },
                                    on_language: proc { |code| self.language = code })
      @sidebar.canvas.pack(side: "left", fill: "y")
      sheet = Tk::Tile::Frame.new(@root, style: "Sheet.TFrame", padding: [32, 26, 14, 14].map { |size| Theme.px(size) })
      sheet.pack(side: "left", fill: "both", expand: true, padx: [0, Theme.px(12)], pady: [Theme.px(4), Theme.px(12)])
      build_header(sheet)
      build_content(sheet)
      bind_keys
      @parts = [@sidebar.canvas, sheet]
    end

    def build_header(sheet)
      @heading = TkVariable.new("")
      @subtitle = TkVariable.new("")
      header = Tk::Tile::Frame.new(sheet)
      header.pack(fill: "x", padx: [0, Theme.px(18)])
      words = Tk::Tile::Frame.new(header)
      words.pack(side: "left")
      Tk::Tile::Label.new(words, textvariable: @heading, style: "Title.TLabel").pack(anchor: "w")
      Tk::Tile::Label.new(words, textvariable: @subtitle, style: "Soft.TLabel").pack(anchor: "w")

      box = Tk::Tile::Frame.new(header, style: "Pit.TFrame", padding: [12, 8].map { |size| Theme.px(size) })
      box.pack(side: "right", anchor: "n", pady: [Theme.px(6), 0])
      Tk::Tile::Label.new(box, text: Theme::ICONS[:search], style: "PitIcon.TLabel").pack(side: "left", padx: [0, Theme.px(8)])
      @search = Tk::Tile::Entry.new(box, textvariable: @query, width: 20, style: "Pit.TEntry", font: Theme.font(:small))
      @search.pack(side: "left")
      Form.outline_on_focus(box, @search)
      Form.placeholder(@search, @query, Todo.t(:search), background: Theme::WASH)
      @query.trace("write") { reload }
    end

    def build_content(sheet)
      @composer = Composer.new(sheet) { add }
      @composer.frame.pack(fill: "x", padx: [0, Theme.px(18)], pady: [Theme.px(20), Theme.px(10)])
      @list = TaskList.new(sheet, toggle: method(:toggle), edit: method(:edit), remove: method(:remove), menu: method(:menu))
      # 줄 배경이 카드 왼쪽 끝과 맞도록 목록 안쪽 여백만큼 당긴다.
      @list.frame.pack(fill: "both", expand: true)
      @toast = Toast.new(@list.frame, on_undo: proc { undo })
    end

    def menu(ids, x, y)
      done = @store.find(ids).all?(&:done)
      popup = TkMenu.new(@root, tearoff: false, background: Theme::SHEET, foreground: Theme::INK, relief: "flat",
                                activebackground: Theme::ACCENT_WASH, activeforeground: Theme::INK)
      popup.add("command", label: Todo.t(done ? :mark_pending : :mark_done), command: proc { toggle(ids) })
      popup.add("command", label: Todo.t(:edit), command: proc { edit(ids.first) }) if ids.size == 1
      popup.add("command", label: Todo.t(:delete), command: proc { remove(ids) })
      popup.popup(x, y)
    end

    def bind_keys
      @root.bind("Control-f") { @search.focus }
      @root.bind("Control-n") { @composer.entry.focus }
      Listing::FILTERS.each.with_index(1) { |name, number| @root.bind("Control-Key-#{number}") { self.filter = name } }
      @root.bind("MouseWheel", proc { |delta| @list.wheel(delta) }, "%D")
      @list.canvas.bind("Control-z") { undo }
      @composer.entry.bind("Down") { @list.canvas.focus }
      @search.bind("Escape") { @query.value = "" }
    end
  end
end
