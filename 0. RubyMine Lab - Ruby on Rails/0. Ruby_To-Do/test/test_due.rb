# frozen_string_literal: true

require_relative "test_helper"

class TestDue < TodoTest
  TODAY = Date.new(2026, 12, 15)

  def test_parse
    {
      "" => nil, "마감 없음" => nil, "오늘" => TODAY, "내일" => TODAY + 1, "일주일 뒤" => TODAY + 7,
      "2026-12-25" => Date.new(2026, 12, 25), "12/25" => Date.new(2026, 12, 25), "12.15" => TODAY,
      "1-5" => Date.new(2027, 1, 5), "Tomorrow" => TODAY + 1, "no due date" => nil
    }.each { |text, date| assert_equal [date], [Todo::Due.parse(text, today: TODAY)], text }
  end

  def test_parse_rejects_unknown_text_and_impossible_dates
    ["어제쯤", "13-45", "2026-02-30", "12"].each do |text|
      assert_raises(Todo::Error, text) { Todo::Due.parse(text, today: TODAY) }
    end
  end

  def test_label
    labels = [nil, TODAY - 3, TODAY, TODAY + 1, TODAY + 10, Date.new(2027, 1, 5)]
             .map { |date| Todo::Due.label(date, today: TODAY) }
    assert_equal ["", "3일 지남", "오늘", "내일", "12월 25일 (금)", "2027년 1월 5일"], labels
  end

  def test_english_label
    dates = [TODAY - 1, TODAY - 3, TODAY, TODAY + 1, TODAY + 10, Date.new(2027, 1, 5)]
    labels = in_language("en") { dates.map { |date| Todo::Due.label(date, today: TODAY) } }
    assert_equal ["1 day late", "3 days late", "Today", "Tomorrow", "Fri, Dec 25", "Jan 5, 2027"], labels
  end
end
