# frozen_string_literal: true

module Todo
  class GUI
    # 아래쪽에 잠깐 떠오르는 알림 띠. 되돌릴 수 있으면 단추가 붙는다.
    class Toast < Surface
      STAY_MS = 7000
      HEIGHT = 46

      attr_reader :message

      def initialize(parent, on_undo:)
        super(parent, background: Theme::SHEET, height: px(HEIGHT))
        @on_undo = on_undo
        @message = ""
      end

      def show_message(message, undo: false, error: false)
        @message = message
        clear
        room = TkWinfo.width(@canvas.winfo_parent) - px(160)
        label = Theme.ellipsize(:small, message, [room, px(200)].max)
        label_width = Theme.measure(:small, label)
        button = undo ? Theme.measure(:small_strong, Todo.t(:undo)) + px(28) : 0
        width = label_width + button + px(44)
        @canvas.configure(width: width)
        band(0, 0, width, px(HEIGHT), fill: error ? Theme::DANGER : Theme::INK, radius: 12)
        text(px(22), px(HEIGHT) / 2, label, font: :small, fill: Theme::SHEET)
        undo_button(width) if undo
        @canvas.place(relx: 0.5, rely: 1.0, y: -px(16), anchor: "s")
        Tk.tk_call("raise", @canvas.path)
        hide_later
      end

      def hide
        @canvas.place_forget
      end

      private

      def undo_button(width)
        size = Theme.measure(:small_strong, Todo.t(:undo)) + px(24)
        x = width - size - px(8)
        band(x, px(7), size, px(HEIGHT - 14), fill: "#34423b", tags: "hover-undo", state: "hidden", radius: 8)
        text(x + size / 2, px(HEIGHT) / 2, Todo.t(:undo), font: :small_strong, fill: "#a9dcc6", anchor: "center")
        zone(x, px(7), size, px(HEIGHT - 14), hover: "hover-undo") { @on_undo.call }
      end

      def hide_later
        Tk.after_cancel(@timer) if @timer
        @timer = Tk.after(STAY_MS) { hide }
      end
    end
  end
end
