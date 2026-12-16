# frozen_string_literal: true

module Todo
  class GUI
    # 할 일 하나를 고치는 창. 저장에 실패하면 닫지 않고 이유를 보여 준다.
    class EditDialog
      attr_reader :window, :title, :priority, :due, :note, :error

      # on_save는 바뀐 값을 받아 저장하는 블록
      def initialize(parent, task, &on_save)
        @on_save = on_save
        @title = TkVariable.new(task.title)
        @priority = TkVariable.new(task.priority)
        @error = TkVariable.new("")
        @window = TkToplevel.new(parent, background: Theme::SHEET)
        @window.withdraw # 위치를 잡은 뒤에 보여 깜빡이지 않게 한다.
        @window.title(Todo.t(:edit_task))
        @window.transient(parent)
        build(task)
        @window.bind("Escape") { close }
        @window.bind("Control-Return") { save }
        @window.protocol("WM_DELETE_WINDOW") { close }
        place(parent)
      end

      def save
        @on_save.call(title: @title.to_s, priority: @priority.to_s, due: @due.date, note: @note.get("1.0", "end"))
        close
      rescue Error => e
        @error.value = e.message
      end

      def close
        @window.grab("release")
        @window.destroy
      end

      private

      def build(task)
        body = Tk::Tile::Frame.new(@window, padding: Theme.px(24))
        body.pack(fill: "both", expand: true)
        Tk::Tile::Label.new(body, text: Todo.t(:edit_task), style: "Dialog.TLabel").pack(anchor: "w")

        @entry = field(body, :title) do |box|
          Tk::Tile::Entry.new(box, textvariable: @title, style: "Pit.TEntry", font: Theme.font(:body), width: 44)
        end
        @entry.bind("Return") { save }

        options = Tk::Tile::Frame.new(body)
        options.pack(fill: "x", pady: [Theme.px(16), 0])
        @due = DateButton.new(options)
        @due.date = task.due_date
        @due.widget.pack(side: "left", padx: [0, Theme.px(14)])
        Form.priority(options, @priority).pack(side: "right")
        Tk::Tile::Label.new(options, text: Todo.t(:priority), style: "Soft.TLabel").pack(side: "right", padx: Theme.px(6))

        @note = field(body, :note) { |box| note_box(box, task.note) }
        buttons(body)
      end

      def field(body, name)
        Tk::Tile::Label.new(body, text: Todo.t(name), style: "Soft.TLabel").pack(anchor: "w", pady: [Theme.px(16), Theme.px(6)])
        box = Tk::Tile::Frame.new(body, style: "Pit.TFrame", padding: [14, 10].map { |size| Theme.px(size) })
        box.pack(fill: "both", expand: name == :note)
        yield(box).tap do |input|
          input.pack(fill: "both", expand: true)
          Form.outline_on_focus(box, input)
        end
      end

      def note_box(box, note)
        text = TkText.new(box, width: 44, height: 5, font: Theme.font(:body), relief: "flat", wrap: "word", undo: true,
                               background: Theme::WASH, foreground: Theme::INK, highlightthickness: 0, borderwidth: 0,
                               selectbackground: Theme::ACCENT, selectforeground: Theme::SHEET,
                               insertbackground: Theme::ACCENT, insertwidth: Theme.px(2))
        text.insert("end", note)
        text.bind("FocusIn") { text.background(Theme::SHEET) }
        text.bind("FocusOut") { text.background(Theme::WASH) }
        # Tab은 글자 대신 다음 칸으로 옮긴다.
        text.bind("Tab") { Tk.tk_call("focus", Tk.tk_call("tk_focusNext", text.path)); Tk.callback_break }
        text
      end

      def buttons(body)
        Tk::Tile::Label.new(body, textvariable: @error, style: "Error.TLabel", wraplength: Theme.px(420))
                       .pack(anchor: "w", pady: Theme.px(8))
        bar = Tk::Tile::Frame.new(body)
        bar.pack(fill: "x")
        Form.submit_button(bar, Todo.t(:save)) { save }.pack(side: "right")
        Tk::Tile::Button.new(bar, text: Todo.t(:cancel), style: "Quiet.TButton", command: proc { close })
                        .pack(side: "right", padx: Theme.px(8))
      end

      # 부모 창 한가운데에 띄운다.
      def place(parent)
        Tk.update_idletasks
        x = TkWinfo.rootx(parent) + (TkWinfo.width(parent) - TkWinfo.reqwidth(@window)) / 2
        y = TkWinfo.rooty(parent) + (TkWinfo.height(parent) - TkWinfo.reqheight(@window)) / 2
        @window.geometry(format("%+d%+d", x, y))
        @window.resizable(false, false)
        Theme.blend_title_bar(@window, Theme::SHEET)
        @window.deiconify
        Tk.update # 보이는 창이어야 grab할 수 있다.
        @window.grab
        @entry.focus
        @entry.selection_range(0, "end")
      end
    end
  end
end
