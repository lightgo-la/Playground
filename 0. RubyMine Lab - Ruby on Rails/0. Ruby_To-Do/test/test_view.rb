# frozen_string_literal: true

require_relative "test_helper"

class TestView < TodoTest
  def test_empty_list
    assert_equal "할 일이 없습니다.", Todo::View.table([])
  end

  def test_long_title_stays_horizontal_and_fits_the_screen
    @store.add("아주 긴 제목 " * 20, due: Date.today - 1234)
    { "ko" => "우선순위", "en" => "Priority" }.to_a.product([60, 80, 120]).each do |(language, heading), width|
      table = in_language(language) { Todo::View.table(@store.all, width: width, color: false) }
      lines = table.lines(chomp: true)

      assert_includes lines[1], heading
      sizes = lines.map { |line| Strings::ANSI.sanitize(line).then { |s| Unicode::DisplayWidth.of(s) } }
      assert_equal 1, sizes.uniq.size, "테두리가 어긋남"
      assert_operator sizes.first, :<=, width
    end
  end
end
