# frozen_string_literal: true

module Todo
  # 목록에서 무엇을 어떤 순서로 보여 줄지 정한다. 화면 코드와 떼어 두어 따로 시험한다.
  class Listing
    FILTERS = %i[all pending today done].freeze

    def initialize(tasks, today: Date.today)
      @tasks = tasks
      @today = today
    end

    # 안 끝난 일 먼저, 그 안에서는 마감이 가깝고 중요한 순서
    def rows(filter: :all, query: "")
      words = query.downcase.split
      @tasks.select { |task| match?(task, filter) && words.all? { |word| text(task).include?(word) } }
            .sort_by { |task| sort_key(task) }
    end

    # 같은 순서를 :late, :today, :upcoming, :none, :done으로 묶는다. 빈 묶음은 빠진다.
    def groups(**options)
      rows(**options).group_by { |task| group_of(task) }
    end

    def counts
      FILTERS.to_h { |filter| [filter, @tasks.count { |task| match?(task, filter) }] }
    end

    def percent_done
      @tasks.empty? ? 0 : 100 * @tasks.count(&:done) / @tasks.size
    end

    private

    def match?(task, filter)
      case filter
      when :all then true
      when :pending then !task.done
      when :today then !task.done && !task.due.nil? && task.due_date <= @today
      when :done then task.done
      end
    end

    def group_of(task)
      return :done if task.done
      return :none unless task.due

      case task.due_date <=> @today
      when -1 then :late
      when 0 then :today
      else :upcoming
      end
    end

    def text(task)
      "#{task.title} #{task.note}".downcase
    end

    def sort_key(task)
      [task.done ? 1 : 0, task.due || "9999-12-31", Store::PRIORITIES.index(task.priority), task.id]
    end
  end
end
