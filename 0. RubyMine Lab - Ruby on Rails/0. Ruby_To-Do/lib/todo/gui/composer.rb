# frozen_string_literal: true

module Todo
  class GUI
    # 새 할 일을 쓰는 카드
    class Composer
      attr_reader :frame, :entry, :title, :priority, :due

      def initialize(parent, &on_submit)
        @title = TkVariable.new("")
        @priority = TkVariable.new("normal")
        @frame = Tk::Tile::Frame.new(parent, style: "Card.TFrame", padding: [18, 14, 12, 12].map { |size| Theme.px(size) })
        TkGrid.columnconfigure(@frame, 1, weight: 1)

        Tk::Tile::Label.new(@frame, text: Theme::ICONS[:add], style: "Icon.TLabel", foreground: Theme::ACCENT)
                       .grid(row: 0, column: 0, padx: [0, Theme.px(10)])
        @entry = Tk::Tile::Entry.new(@frame, textvariable: @title, style: "Bare.TEntry", font: Theme.font(:body))
        @entry.grid(row: 0, column: 1, sticky: "ew", padx: [0, Theme.px(8)])
        @entry.bind("Return") { on_submit.call }
        Form.outline_on_focus(@frame, @entry)
        Form.placeholder(@entry, @title, Todo.t(:new_task), background: Theme::SHEET)

        options = Tk::Tile::Frame.new(@frame)
        options.grid(row: 1, column: 0, columnspan: 2, sticky: "ew", pady: [Theme.px(12), 0])
        @due = DateButton.new(options)
        @due.widget.pack(side: "left", padx: [0, Theme.px(14)])
        Tk::Tile::Label.new(options, text: Todo.t(:priority), style: "Soft.TLabel").pack(side: "left", padx: [0, Theme.px(6)])
        Form.priority(options, @priority).pack(side: "left")
        Form.submit_button(options, Todo.t(:add), &on_submit).pack(side: "right")
      end

      def attributes
        { priority: @priority.to_s, due: @due.date }
      end

      def reset
        @title.value = ""
        @priority.value = "normal"
        @due.date = nil
      end
    end
  end
end
