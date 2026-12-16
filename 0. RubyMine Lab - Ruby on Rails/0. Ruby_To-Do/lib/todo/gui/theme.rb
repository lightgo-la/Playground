# frozen_string_literal: true

require "fiddle"

# 창을 만들기 전에 켜야 고해상도 화면에서 글자가 흐리지 않다.
if Gem.win_platform?
  begin
    set_awareness = Fiddle.dlopen("shcore.dll")["SetProcessDpiAwareness"]
    Fiddle::Function.new(set_awareness, [Fiddle::TYPE_INT], Fiddle::TYPE_INT).call(1)
  rescue Fiddle::DLError
    nil # 오래된 Windows에는 없다. 흐릴 뿐 동작은 같다.
  end
end

require "tk"
require "tkextlib/tile"
require_relative "paint"

# tk 0.6.0은 넘겨받은 빈 문자열을 직접 고치려 해서, 고정된 ""이면 FrozenError가 난다.
TclTkIp.prepend(Module.new do
  def _toUTF8(str, enc = nil)
    super(str.empty? ? +"" : str, enc)
  end
end)

module Todo
  class GUI
    # 색, 글꼴, ttk 부품 모양
    module Theme
      DESK = "#eceeeb"         # 창 바탕과 제목 표시줄
      DESK_HOVER = "#e1e5e1"
      SHEET = "#ffffff"        # 내용이 놓이는 종이
      WASH = "#f4f6f4"         # 마우스를 올린 줄, 입력 칸
      LINE = "#dfe4e0"
      LINE_STRONG = "#a9b3ad"
      INK = "#17201c"
      SOFT = "#5b6761"
      FAINT = "#7c8781"
      ACCENT = "#1e5b49"
      ACCENT_HOVER = "#174a3b"
      ACCENT_WASH = "#e2ede8"
      DANGER = "#b23622"
      DANGER_WASH = "#fae9e5"
      GOLD = "#8a5a0b"
      GOLD_WASH = "#f9efd9"

      ICONS = { add: 0xE710, search: 0xE721, edit: 0xE70F, trash: 0xE74D, all: 0xE8FD, pending: 0xE823, today: 0xE787,
                done: 0xE930, left: 0xE76B, right: 0xE76C }.transform_values { |code| [code].pack("U") }.freeze

      module_function

      # 96dpi 기준 픽셀을 현재 화면 배율에 맞춘다.
      def px(size)
        @scale ||= TkWinfo.fpixels(Tk.root, "1i") / 96.0
        (size * @scale).round
      end

      # Tcl 글꼴 이름. 예: font(:body), font(:title)
      def font(name)
        fonts.fetch(name)
      end

      def fonts
        @fonts ||= begin
          families = TkFont.families
          pick = ->(*names) { names.find { |name| families.include?(name) } || "TkDefaultFont" }
          body = pick["Noto Sans KR", "맑은 고딕", "Malgun Gothic"]
          medium = families.include?("Noto Sans KR Medium") && body == "Noto Sans KR" ? "{Noto Sans KR Medium} %d" : "{#{body}} %d bold"
          icon = pick["Segoe Fluent Icons", "Segoe MDL2 Assets"]
          numeral = pick["Segoe UI Variable Display Semib", "Segoe UI Semibold", body]
          { body: "{#{body}} 11", strong: format(medium, 11), done: "{#{body}} 11 overstrike", small: "{#{body}} 9",
            small_strong: format(medium, 9), title: format(medium, 21), dialog: format(medium, 15),
            numeral: "{#{numeral}} 44", percent: "{#{numeral}} 14", icon: "{#{icon}} 12", icon_small: "{#{icon}} 10" }
        end
      end

      def measure(name, text)
        Tk.tk_call("font", "measure", font(name), text).to_i
      end

      # 폭을 넘는 글은 끝을 …로 줄인다.
      def ellipsize(name, text, width)
        return text if measure(name, text) <= width

        size = (0..text.length).bsearch { |cut| measure(name, "#{text[0, cut]}…") > width } || text.length
        "#{text[0, [size - 1, 0].max].rstrip}…"
      end

      def apply
        Tk::Tile::Style.theme_use("clam")
        configure(".", background: SHEET, foreground: INK, font: font(:body), focuscolor: SHEET)
        TkOption.add("*Menu.font", font(:body))
        frames
        labels
        fields
        buttons
        scrollbar
      end

      # 제목 표시줄을 창 바탕색으로 물들여 한 장처럼 보이게 한다(Windows 11, 이전 버전에서는 무시된다).
      def blend_title_bar(window, color)
        red, green, blue = Paint.rgb(color)
        window_attribute(window, 35, blue << 16 | green << 8 | red)
      end

      def round_corners(window)
        window_attribute(window, 33, 2)
      end

      def window_attribute(window, attribute, value)
        Tk.update_idletasks
        handle = Tk.ip_eval("wm frame #{window.path}").hex
        @dwm ||= Fiddle::Function.new(Fiddle.dlopen("dwmapi.dll")["DwmSetWindowAttribute"],
                                      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
                                      Fiddle::TYPE_INT)
        @dwm.call(handle, attribute, [value].pack("L"), 4)
      rescue Fiddle::DLError
        nil
      end

      # ---- ttk 부품 ----

      def frames
        image_element("Sheet.paper", slice(18, SHEET), border: 18)
        layout("Sheet.TFrame", "Sheet.paper")
        configure("Desk.TFrame", background: DESK)
        configure("Sheet.TFrame", background: DESK)
        image_element("Card.edge", slice(12, SHEET, LINE), "focus", slice(12, SHEET, ACCENT), border: 12)
        layout("Card.TFrame", "Card.edge")
        image_element("Pit.edge", slice(10, WASH), "focus", slice(10, SHEET, ACCENT), border: 10)
        layout("Pit.TFrame", "Pit.edge")
      end

      def labels
        configure("Title.TLabel", font: font(:title))
        configure("Dialog.TLabel", font: font(:dialog))
        configure("Soft.TLabel", foreground: SOFT, font: font(:small))
        configure("Error.TLabel", foreground: DANGER, font: font(:small))
        configure("Icon.TLabel", foreground: FAINT, font: font(:icon))
        configure("PitIcon.TLabel", background: WASH, foreground: FAINT, font: font(:icon_small))
      end

      # 테두리 없는 입력 칸. 테두리는 감싸는 프레임(Card, Pit)이 그린다.
      def fields
        Tk.ip_eval("ttk::style layout Bare.TEntry {Entry.padding -sticky nswe -children {Entry.textarea -sticky nswe}}")
        Tk.ip_eval("ttk::style layout Pit.TEntry {Entry.padding -sticky nswe -children {Entry.textarea -sticky nswe}}")
        configure("Bare.TEntry", background: SHEET, fieldbackground: SHEET, padding: 0, selectbackground: ACCENT,
                                 selectforeground: SHEET, insertcolor: ACCENT, insertwidth: px(2))
        configure("Pit.TEntry", background: WASH, fieldbackground: WASH, padding: 0, selectbackground: ACCENT,
                                selectforeground: SHEET, insertcolor: ACCENT, insertwidth: px(2))
        map("Bare.TEntry", selectbackground: [], selectforeground: [])
        map("Pit.TEntry", background: ["focus", SHEET], fieldbackground: ["focus", SHEET], selectbackground: [],
                          selectforeground: [])
      end

      def buttons
        button("Primary", slice(9, ACCENT), "pressed", slice(9, INK), "active", slice(9, ACCENT_HOVER),
               "focus", slice(9, ACCENT, INK, 2), color: SHEET, padding: [22, 8])
        button("Quiet", slice(9, SHEET, LINE), "pressed", slice(9, LINE), "active", slice(9, WASH, LINE_STRONG),
               "focus", slice(9, SHEET, ACCENT, 2), color: INK, padding: [14, 8])
        button("Segment", slice(9, SHEET), "selected", slice(9, ACCENT_WASH), "active", slice(9, WASH),
               "focus", slice(9, SHEET, ACCENT), color: SOFT, padding: [12, 8])
        map("Segment.Toolbutton", foreground: ["selected", ACCENT, "active", INK])
      end

      def button(name, *images, color:, padding:)
        style = name == "Segment" ? "Segment.Toolbutton" : "#{name}.TButton"
        image_element("#{name}.face", *images, border: 9)
        Tk.ip_eval("ttk::style layout #{style} {#{name}.face -sticky nswe -children " \
                   "{Button.padding -sticky nswe -children {Button.label -sticky nswe}}}")
        configure(style, background: SHEET, foreground: color, font: font(:small_strong), anchor: "center",
                         width: "", padding: padding.map { |size| px(size) })
        map(style, background: []) # clam이 마우스를 올릴 때 칠하는 바탕을 없앤다.
      end

      # 화살표 없는 가는 막대
      def scrollbar
        thumb = ->(color) { Paint.box(px(8), px(8), radius: px(4), fill: color, stretch: 100) }
        image_element("Slim.thumb", thumb[LINE], "active", thumb[LINE_STRONG], border: 4)
        Tk.ip_eval("ttk::style layout Slim.Vertical.TScrollbar {Slim.Vertical.Scrollbar.trough -sticky ns -children " \
                   "{Slim.thumb -expand 1 -sticky nswe}}")
        configure("Slim.Vertical.TScrollbar", troughcolor: SHEET, background: SHEET, bordercolor: SHEET,
                                              lightcolor: SHEET, darkcolor: SHEET, borderwidth: 0, arrowsize: px(8))
      end

      # ttk가 네 모서리는 그대로 두고 가운데를 타일처럼 되풀이해 채우는 그림.
      # 가운데가 작으면 넓은 바탕을 수만 번 나눠 칠해 창이 몇 초씩 멈추므로 넉넉히 키워 둔다.
      def slice(radius, fill, border = fill, line = 1)
        size = px(radius) * 2 + 4
        Paint.box(size, size, radius: px(radius), fill: fill, border: border, line: px(line), stretch: 160)
      end

      def image_element(name, image, *states, border:)
        spec = [image, *states].map { |part| part.is_a?(TkPhotoImage) ? part.path : part }
        Tk.ip_eval("ttk::style element create #{name} image {#{spec.join(' ')}} -border #{px(border)} -padding 0 " \
                   "-width #{px(border) * 2} -height #{px(border) * 2} -sticky nswe")
      end

      def layout(style, element)
        Tk.ip_eval("ttk::style layout #{style} {#{element} -sticky nswe}")
      end

      def configure(style, **options)
        Tk.tk_call("ttk::style", "configure", style, *options.flat_map { |key, value| ["-#{key}", value] })
      end

      def map(style, **options)
        Tk.tk_call("ttk::style", "map", style, *options.flat_map { |key, value| ["-#{key}", value] })
      end
    end
  end
end
