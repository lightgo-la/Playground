# frozen_string_literal: true

require "pastel"
require "strings"
require "tty-screen"
require "tty-table"

module Todo
  # tty-table로 목록을 그린다.
  module View
    HEADER = %i[col_id col_status priority col_due title].freeze
    # 제목을 뺀 나머지 칸과 테두리가 차지하는 폭
    FIXED_WIDTH = 47

    module_function

    def table(tasks, width: TTY::Screen.width, color: $stdout.tty?)
      return Todo.t(:no_tasks) if tasks.empty?

      pastel = Pastel.new(enabled: color)
      # 표가 화면보다 넓으면 tty-table이 세로로 뒤집으므로 제목을 미리 줄바꿈한다.
      title_width = [width - FIXED_WIDTH, 10].max
      labels = Store.priority_labels
      rows = tasks.map do |task|
        priority = labels.fetch(task.priority)
        due = Due.label(task.due_date)
        [
          task.id.to_s,
          task.done ? pastel.green(Todo.t(:status_done)) : Todo.t(:status_open),
          task.priority == "high" ? pastel.red(priority) : priority,
          task.overdue? ? pastel.red(due) : due,
          Strings.wrap(task.title, title_width)
        ]
      end
      header = HEADER.map { |key| Todo.t(key) }
      TTY::Table.new(header, rows).render(:unicode, padding: [0, 1], multiline: true, width: [width, 80].max)
    end
  end
end
