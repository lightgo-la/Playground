# frozen_string_literal: true

require_relative "test_helper"
require_relative "../lib/todo/gui"

# 실제 창을 투명하게 띄워 놓고 마우스와 키보드 이벤트로 조작한다.
class TestGUI < TodoTest
  # Tk는 프로세스에 루트 창이 하나뿐이라 창은 한 번만 만들고 저장 파일만 바꾼다.
  def self.gui(store)
    @gui ||= begin
      Tk.root.attributes("alpha", 0.0)
      Todo::GUI.new(store)
    end
    @gui.instance_variable_set(:@store, store)
    @gui.instance_variable_set(:@undo, nil)
    @gui
  end

  def setup
    super
    @gui = self.class.gui(@store)
    @gui.composer.reset
    @gui.query.value = ""
    @gui.filter = :all
    @gui.list.select([])
    @gui.toast.hide
    Tk.update
    # 이벤트 처리 중에 난 오류는 Tk가 삼키므로 모아 두었다가 실패로 만든다.
    @event_errors = []
    TkBgError.set_handler(proc { |message| @event_errors << message })
  end

  def teardown
    Tk.update
    assert_empty @event_errors
    super
  end

  def test_add_clears_the_form_and_selects_the_new_task
    @gui.composer.title.value = "우유 사기 {a} [b] $c"
    @gui.composer.priority.value = "high"
    @gui.composer.due.date = Date.today + 1
    @gui.add

    task = @store.all.first
    assert_equal ["우유 사기 {a} [b] $c", "high", (Date.today + 1).iso8601], [task.title, task.priority, task.due]
    assert_equal ["", "normal", nil],
                 [@gui.composer.title.to_s, @gui.composer.priority.to_s, @gui.composer.due.date]
    assert_equal [1], @gui.list.selected
    assert_includes drawn, "우유 사기 {a} [b] $c"
  end

  def test_blank_title_is_refused_with_a_reason
    @gui.composer.priority.value = "high"
    @gui.add

    assert_empty @store.all
    assert_equal "high", @gui.composer.priority.to_s
    assert_includes @gui.toast.message, "제목"
  end

  def test_added_task_is_visible_even_when_a_filter_would_hide_it
    @gui.query.value = "다른 것"
    @gui.filter = :done
    @gui.composer.title.value = "새 일"
    @gui.add

    assert_equal :all, @gui.filter
    assert_includes drawn, "새 일"
  end

  def test_clicking_the_circle_toggles_only_that_row
    seed("하나", "둘")
    click(*@gui.list.check_position(2))
    assert_equal [false, true], @store.all.map(&:done)

    click(*@gui.list.check_position(2))
    assert_equal [false, false], @store.all.map(&:done)
  end

  def test_clicking_a_title_only_selects_and_empty_space_clears
    seed("하나", "둘")
    x, y = @gui.list.check_position(2)
    click(x + 80, y)
    assert_equal [2], @gui.list.selected

    click(x + 80, TkWinfo.height(@gui.list.canvas) - 5)
    assert_empty @gui.list.selected
    assert_equal [false, false], @store.all.map(&:done)
  end

  def test_row_tools_edit_and_remove
    seed("하나", "둘")
    _, y = @gui.list.check_position(1)
    right = @gui.list.instance_variable_get(:@tools)[1]
    click(right - Todo::GUI::Theme.px(50), y)
    assert_equal "하나", @gui.dialog.title.to_s
    @gui.dialog.close

    click(right - Todo::GUI::Theme.px(18), y)
    assert_equal ["둘"], @store.all.map(&:title)
  end

  def test_double_click_opens_the_editor_for_that_row
    seed("하나", "둘")
    x, y = @gui.list.check_position(2)
    2.times { @gui.list.canvas.event_generate("ButtonPress-1", x: x + 80, y: y) }
    Tk.update

    assert_equal "둘", @gui.dialog.title.to_s
    @gui.dialog.close
  end

  def test_range_and_additive_selection
    seed("하나", "둘", "셋", "넷")
    at = ->(id) { @gui.list.check_position(id).then { |x, y| [x + 80, y] } }
    @gui.list.press(*at[2])
    @gui.list.press(*at[4], :range)
    assert_equal [2, 3, 4], @gui.list.selected.sort

    @gui.list.press(*at[1], :range)
    assert_equal [1, 2], @gui.list.selected.sort

    @gui.list.press(*at[4], :add)
    @gui.list.press(*at[1], :add)
    assert_equal [2, 4], @gui.list.selected.sort
  end

  def test_keyboard
    seed("하나", "둘", "셋")
    key("Down")
    key("Down")
    assert_equal [2], @gui.list.selected
    key("space")
    assert_equal [false, true, false], @store.all.map(&:done)
    key("Control-z")
    refute @store.all.any?(&:done)
    key("Control-a")
    key("Delete")
    assert_empty @store.all
    key("Control-z")
    assert_equal 3, @store.all.size
  end

  def test_delete_and_undo_restores_everything
    @store.add("하나", priority: "high", due: Date.today, note: "메모")
    @store.add("둘")
    before = @store.all
    @gui.remove([1, 2])
    assert_empty @store.all

    @gui.undo
    assert_equal before, @store.all
  end

  def test_undo_of_clear_done_does_not_overwrite_a_new_task
    seed("끝난 일")
    @store.complete([1])
    @gui.reload
    @gui.clear_done
    @store.add("CLI에서 추가")
    @gui.undo

    assert_equal [[1, "CLI에서 추가"], [2, "끝난 일"]], @store.all.map { |task| [task.id, task.title] }
  end

  def test_sidebar_zones_change_the_filter
    seed("하나")
    zone = @gui.sidebar.zones[3]
    @gui.sidebar.press(zone.x + 5, zone.y + 5)
    assert_equal :done, @gui.filter
    assert_includes drawn, "아직 완료한 일이 없습니다"
  end

  def test_date_picker_by_mouse_and_keyboard
    button = @gui.composer.due
    button.open
    button.popup.choose(Date.new(2030, 1, 5))
    assert_equal Date.new(2030, 1, 5), button.date

    button.open
    key("Right", button.popup.canvas)
    key("Down", button.popup.canvas)
    key("Return", button.popup.canvas)
    assert_equal Date.new(2030, 1, 13), button.date

    button.open
    key("Escape", button.popup.canvas)
    assert_equal Date.new(2030, 1, 13), button.date
  end

  def test_calendar_buttons_fit_in_every_language
    Todo::Lang::NAMES.each_key do |code|
      in_language(code) do
        button = @gui.composer.due
        button.open
        width = TkWinfo.width(button.popup.canvas)
        button.popup.zones.each { |zone| assert_operator zone.x + zone.width, :<=, width, code }
        button.popup.close
      end
    end
  end

  def test_edit_dialog_stays_open_until_input_is_valid
    seed("하나")
    @gui.edit(1)
    dialog = @gui.dialog
    dialog.title.value = "  "
    dialog.save
    assert_includes dialog.error.to_s, "제목"
    assert_equal "하나", @store.all.first.title

    dialog.title.value = "바꾼 제목"
    dialog.due.date = Date.today
    dialog.note.insert("end", "첫 줄\n둘째 줄")
    dialog.save
    task = @store.all.first
    assert_equal ["바꾼 제목", Date.today.iso8601, "첫 줄\n둘째 줄"], [task.title, task.due, task.note]

    @gui.undo
    assert_equal ["하나", nil, ""], @store.all.first.then { |t| [t.title, t.due, t.note] }
  end

  def test_long_title_is_shortened_to_fit
    seed("아주 긴 제목 " * 40)
    shown = drawn.find { |text| text.start_with?("아주 긴") }
    assert shown.end_with?("…")
    assert_operator Todo::GUI::Theme.measure(:body, shown), :<, TkWinfo.width(@gui.list.canvas)
  end

  def test_switching_language_redraws_everything_and_keeps_the_draft
    seed("우유")
    @gui.remove([1])
    @gui.composer.title.value = "쓰던 글"
    @gui.composer.priority.value = "high"
    @gui.composer.due.date = Date.today
    @gui.composer.entry.focus(true)
    Tk.update

    zone = @gui.sidebar.zones.last
    @gui.sidebar.canvas.event_generate("ButtonRelease-1", x: zone.x + 5, y: zone.y + 5)
    Tk.update
    assert_equal ["en", "To-do"], [Todo::Lang.current, @gui.root.title]
    assert_equal({ "language" => "en" }, JSON.parse(File.read(File.join(@dir, "settings.json"))))
    assert_equal ["쓰던 글", "high", Date.today],
                 [@gui.composer.title.to_s, @gui.composer.priority.to_s, @gui.composer.due.date]
    assert_includes drawn, "No tasks yet"
    refute(all_text.any? { |text| text.match?(/[가-힣]/) && !["쓰던 글", "한국어"].include?(text) }, all_text.inspect)

    @gui.undo
    assert_includes drawn, "우유"
    @gui.query.value = "없는 말"
    assert_includes drawn, "No matching tasks"
  ensure
    @gui.language = "ko"
    Tk.update
  end

  def test_damaged_file_is_reported_and_kept
    File.write(@path, "{깨짐")
    @gui.reload
    assert_includes @gui.toast.message, "읽을 수 없습니다"

    @gui.composer.title.value = "새 일"
    @gui.add
    assert_equal "{깨짐", File.read(@path, encoding: "UTF-8")
    assert_equal "새 일", @gui.composer.title.to_s
  end

  private

  def seed(*titles)
    titles.each { |title| @store.add(title) }
    @gui.reload
    Tk.update
  end

  # 창 전체에 보이는 글
  def all_text(path = ".")
    own = if Tk.ip_eval("winfo class #{path}") == "Canvas" then drawn(path)
          else [Tk.ip_eval("if {[catch {#{path} cget -text} value]} {set value {}}; set value")]
          end
    own + Tk.ip_eval("winfo children #{path}").split.flat_map { |child| all_text(child) }
  end

  # 목록에 그려진 글
  def drawn(path = @gui.list.canvas.path)
    Tk.ip_eval("#{path} find all").split.select { |id| Tk.ip_eval("#{path} type #{id}") == "text" }
      .map { |id| Tk.tk_call(path, "itemcget", id, "-text") }
  end

  def click(x, y)
    # 같은 자리를 잇달아 눌러도 더블클릭이 되지 않게 시각을 벌린다.
    @@time = (defined?(@@time) ? @@time : 0) + 10_000
    @gui.list.canvas.event_generate("ButtonPress-1", x: x, y: y, time: @@time)
    @gui.list.canvas.event_generate("ButtonRelease-1", x: x, y: y, time: @@time + 50)
    Tk.update
  end

  def key(name, widget = @gui.list.canvas)
    widget.focus(true)
    Tk.update
    widget.event_generate(name)
    Tk.update
  end
end
