# frozen_string_literal: true

require "date"

module Todo
  # 마감일을 읽고 보여 주는 규칙. GUI와 CLI가 함께 쓴다.
  module Due
    # 화면 언어와 상관없이 두 언어를 모두 알아듣는다.
    NONE = ["", "마감 없음", "no due date"].freeze
    DAYS_AHEAD = { "오늘" => 0, "내일" => 1, "모레" => 2, "일주일 뒤" => 7,
                   "today" => 0, "tomorrow" => 1, "in a week" => 7 }.freeze

    module_function

    # "오늘", "12-25", "2026-12-25" 같은 입력을 Date로 바꾼다. 비어 있으면 nil.
    def parse(text, today: Date.today)
      text = text.to_s.strip.downcase
      return if NONE.include?(text)
      return today + DAYS_AHEAD[text] if DAYS_AHEAD.key?(text)

      case text
      when %r{\A(\d{4})[-./](\d{1,2})[-./](\d{1,2})\z}
        Date.new($1.to_i, $2.to_i, $3.to_i)
      when %r{\A(\d{1,2})[-./](\d{1,2})\z}
        # 연도를 빼면 다가오는 날짜로 본다.
        date = Date.new(today.year, $1.to_i, $2.to_i)
        date < today ? Date.new(today.year + 1, $1.to_i, $2.to_i) : date
      else
        raise Date::Error
      end
    rescue Date::Error
      raise Error, Todo.t(:bad_due, text: text)
    end

    def label(date, today: Date.today)
      return "" unless date

      days = (date - today).to_i
      return Todo.t(:days_late, count: -days) if days.negative?
      return Todo.t(:today) if days.zero?
      return Todo.t(:tomorrow) if days == 1

      Lang.day(date, with_year: date.year != today.year)
    end
  end
end
