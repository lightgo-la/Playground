# frozen_string_literal: true

module Todo
  class GUI
    # 새로 쓰기 카드와 수정 창이 함께 쓰는 입력 부품
    module Form
      module_function

      # 우선순위 세 단추. 고른 값은 variable에 "high" 같은 저장값으로 들어간다.
      def priority(parent, variable)
        Tk::Tile::Frame.new(parent).tap do |box|
          Store.priority_labels.each do |value, label|
            Tk::Tile::Radiobutton.new(box, text: label, value: value, variable: variable, style: "Segment.Toolbutton")
                                 .pack(side: "left", padx: [0, Theme.px(2)])
          end
        end
      end

      # 테두리가 있는 상자 안의 입력 칸. 초점이 오면 테두리 색이 바뀐다.
      def outline_on_focus(box, entry)
        entry.bind("FocusIn") { box.ttk_state("focus") }
        entry.bind("FocusOut") { box.ttk_state("!focus") }
      end

      # 비어 있고 초점이 없을 때만 보이는 안내 글.
      # 초점이 있을 때도 보이면 조합 중인 한글과 겹친다.
      def placeholder(entry, variable, text, background:)
        label = Tk::Tile::Label.new(entry, text: text, foreground: Theme::FAINT, background: background,
                                           font: entry.cget(:font), cursor: "xterm")
        refresh = proc do
          next unless TkWinfo.exist?(label) # 언어를 바꿔 화면을 새로 만든 뒤에 늦게 불릴 수 있다.

          hidden = Tk.focus&.path == entry.path || !variable.to_s.empty?
          hidden ? label.place_forget : label.place(x: 0, rely: 0.5, anchor: "w")
        end
        label.bind("ButtonPress-1") { entry.focus }
        entry.bind_append("FocusIn") { label.place_forget }
        entry.bind_append("FocusOut") { Tk.after_idle { refresh.call } }
        variable.trace("write", refresh)
        refresh.call
      end

      # 한글은 마지막 글자가 조합 중이면 아직 입력 칸에 없다. 초점을 옮겨 확정시킨 뒤 읽는다.
      def submit_button(parent, text)
        button = Tk::Tile::Button.new(parent, text: text, style: "Primary.TButton")
        button.command do
          button.focus
          Tk.update
          yield
        end
        button
      end
    end
  end
end
