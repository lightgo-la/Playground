# frozen_string_literal: true

require "fileutils"
require "json"

module Todo
  # 화면에 나오는 모든 글. 창과 두 CLI가 함께 쓴다.
  # 언어는 TODO_LANG 환경 변수, 저장된 설정, 운영체제 언어 순으로 정한다.
  module Lang
    NAMES = { "ko" => "한국어", "en" => "English" }.freeze

    # 값이 배열이면 [count가 1일 때, 그 밖]이다.
    TEXTS = {
      "ko" => {
        app: "할 일",
        high: "높음", normal: "보통", low: "낮음", priority: "우선순위",

        filter_all: "전체", filter_pending: "진행 중", filter_today: "오늘까지", filter_done: "완료",
        title_all: "모든 할 일", title_pending: "진행 중", title_today: "오늘까지", title_done: "완료한 일",
        group_late: "지난 일", group_today: "오늘", group_upcoming: "예정", group_none: "마감 없음", group_done: "완료",

        remaining: "남은 일 %{count}건", remaining_late: "남은 일 %{count}건, 그중 %{late}건은 마감이 지났습니다",
        all_finished: "모두 끝냈습니다", progress: "%{count}건 중 %{done}건 완료", clear_done: "완료 항목 비우기",

        new_task: "새 할 일을 적고 Enter", search: "제목과 메모 검색", add: "추가", save: "저장", cancel: "취소",
        edit: "수정", edit_task: "할 일 수정", delete: "삭제", title: "제목", note: "메모", undo: "되돌리기",
        mark_done: "완료로 표시", mark_pending: "다시 진행",

        added: "추가했습니다: %{what}", completed: "완료했습니다: %{what}", reopened: "다시 진행 중입니다: %{what}",
        removed: "삭제했습니다: %{what}", updated: "수정했습니다: %{what}", undone: "되돌렸습니다.",
        several: "%{count}건",

        empty_search: "찾는 할 일이 없습니다", empty_search_hint: "다른 말로 검색하거나 Esc로 검색을 지우세요.",
        empty_all: "아직 할 일이 없습니다", empty_all_hint: "위 칸에 적고 Enter를 누르면 여기에 쌓입니다.",
        empty_done: "아직 완료한 일이 없습니다", empty_done_hint: "동그라미를 누르면 완료로 바뀝니다.",
        empty_left: "남은 일이 없습니다", empty_left_hint: "새로 떠오른 일이 있으면 위에 적어 두세요.",

        no_due: "마감 없음", today: "오늘", tomorrow: "내일", in_a_week: "일주일 뒤", clear_due: "마감 없음", days_late: "%{count}일 지남",

        bad_file: "저장 파일을 읽을 수 없습니다: %{path}", cannot_open: "저장 파일을 열 수 없습니다: %{reason}",
        cannot_save: "저장하지 못했습니다: %{reason}", title_required: "제목을 입력하세요.",
        bad_priority: "우선순위는 %{choices} 중 하나여야 합니다.", id_required: "번호를 하나 이상 입력하세요.",
        unknown_id: "%{id}번 할 일이 없습니다.",
        bad_due: "마감일 '%{text}'을(를) 알 수 없습니다. 예: 오늘, 12-25, 2026-12-25",
        bad_language: "언어는 %{choices} 중 하나여야 합니다.",

        error: "오류: %{message}", interrupted: "중단했습니다.", no_tasks: "할 일이 없습니다.",
        col_id: "번호", col_status: "상태", col_due: "마감일", status_done: "완료", status_open: "대기",
        cli_added: "추가: %{what}", cli_completed: "완료: %{what}", cli_removed: "삭제: %{what}", cli_canceled: "취소했습니다.",
        cli_language: "언어: %{name}",

        terminal_only: "대화형 입력은 터미널에서만 쓸 수 있습니다.",
        select_help: "(↑/↓ 이동, Enter 선택)", multi_help: "(↑/↓ 이동, Space 표시, Enter 확정)",
        what_next: "무엇을 할까요?", menu_complete: "완료 처리", quit: "종료",
        ask_title: "제목: ", empty_title: "제목이 비어 있어 추가하지 않았습니다.",
        pick_done: "완료한 일", pick_removed: "삭제할 일", nothing_to_pick: "고를 항목이 없습니다.",
        confirm_removal: "%{count}건을 삭제할까요?",

        help_add: "할 일을 추가합니다", help_list: "목록을 봅니다", help_done: "완료로 표시합니다", help_remove: "삭제합니다",
        help_menu: "대화형 메뉴를 엽니다", help_lang: "언어를 보거나 바꿉니다",
        help_due: "마감일 (오늘, 12-25, 2026-12-25)", help_pending: "끝나지 않은 일만", help_yes: "확인 없이 삭제",
        arg_title: "제목", arg_ids: "번호", arg_lang: "언어"
      },
      "en" => {
        app: "To-do",
        high: "High", normal: "Normal", low: "Low", priority: "Priority",

        filter_all: "All", filter_pending: "In progress", filter_today: "Due today", filter_done: "Done",
        title_all: "All tasks", title_pending: "In progress", title_today: "Due today", title_done: "Completed",
        group_late: "Overdue", group_today: "Today", group_upcoming: "Upcoming", group_none: "No due date", group_done: "Done",

        remaining: ["1 task left", "%{count} tasks left"],
        remaining_late: ["1 task left, %{late} overdue", "%{count} tasks left, %{late} overdue"],
        all_finished: "All done", progress: "%{done} of %{count} done", clear_done: "Clear completed",

        new_task: "Type a new task and press Enter", search: "Search titles and notes", add: "Add", save: "Save",
        cancel: "Cancel", edit: "Edit", edit_task: "Edit task", delete: "Delete", title: "Title", note: "Note", undo: "Undo",
        mark_done: "Mark as done", mark_pending: "Mark as not done",

        added: "Added: %{what}", completed: "Completed: %{what}", reopened: "Reopened: %{what}",
        removed: "Deleted: %{what}", updated: "Updated: %{what}", undone: "Undone.",
        several: ["1 task", "%{count} tasks"],

        empty_search: "No matching tasks", empty_search_hint: "Try other words, or press Esc to clear the search.",
        empty_all: "No tasks yet", empty_all_hint: "Type one above and press Enter to see it here.",
        empty_done: "Nothing completed yet", empty_done_hint: "Click a circle to complete a task.",
        empty_left: "Nothing left to do", empty_left_hint: "If something comes to mind, write it down above.",

        no_due: "No due date", today: "Today", tomorrow: "Tomorrow", in_a_week: "In a week", clear_due: "Clear",
        days_late: ["1 day late", "%{count} days late"],

        bad_file: "Cannot read the saved file: %{path}", cannot_open: "Cannot open the saved file: %{reason}",
        cannot_save: "Could not save: %{reason}", title_required: "Enter a title.",
        bad_priority: "Priority must be one of: %{choices}.", id_required: "Enter at least one task number.",
        unknown_id: "There is no task %{id}.",
        bad_due: "Unknown due date '%{text}'. Examples: today, 12-25 (month-day), 2026-12-25",
        bad_language: "Language must be one of: %{choices}.",

        error: "Error: %{message}", interrupted: "Interrupted.", no_tasks: "No tasks.",
        col_id: "No.", col_status: "Status", col_due: "Due", status_done: "Done", status_open: "Open",
        cli_added: "Added: %{what}", cli_completed: "Completed: %{what}", cli_removed: "Deleted: %{what}", cli_canceled: "Canceled.",
        cli_language: "Language: %{name}",

        terminal_only: "Interactive input works only in a terminal.",
        select_help: "(↑/↓ move, Enter select)", multi_help: "(↑/↓ move, Space mark, Enter confirm)",
        what_next: "What would you like to do?", menu_complete: "Complete", quit: "Quit",
        ask_title: "Title: ", empty_title: "Nothing was added because the title is empty.",
        pick_done: "Completed tasks", pick_removed: "Tasks to delete", nothing_to_pick: "There is nothing to choose from.",
        confirm_removal: ["Delete 1 task?", "Delete %{count} tasks?"],

        help_add: "Add a task", help_list: "Show the list", help_done: "Mark tasks as done", help_remove: "Delete tasks",
        help_menu: "Open the interactive menu", help_lang: "Show or change the language",
        help_due: "Due date (today, 12-25, 2026-12-25)", help_pending: "Only unfinished tasks",
        help_yes: "Delete without asking", arg_title: "TITLE", arg_ids: "NUMBER", arg_lang: "LANGUAGE"
      }
    }.freeze

    WEEKDAYS = { "ko" => %w[일 월 화 수 목 금 토], "en" => %w[Sun Mon Tue Wed Thu Fri Sat] }.freeze

    module_function

    def current
      @current ||= [ENV.fetch("TODO_LANG", nil), saved, system_language].find { |code| NAMES.key?(code) }
    end

    # 언어를 바꾸고 다음에 열 때도 쓰도록 저장한다.
    def use(code)
      raise Error, text(:bad_language, choices: NAMES.keys.join(", ")) unless NAMES.key?(code)

      FileUtils.mkdir_p(File.dirname(path))
      File.write(path, JSON.generate(language: code))
      @current = code
    rescue SystemCallError => e
      raise Error, text(:cannot_save, reason: e.message)
    end

    def text(key, **values)
      template = TEXTS.fetch(current).fetch(key)
      template = template[values[:count] == 1 ? 0 : 1] if template.is_a?(Array)
      format(template, values)
    end

    # ---- 날짜 ----

    def weekdays = WEEKDAYS.fetch(current)

    def weekday(date)
      korean? ? "#{weekdays[date.wday]}요일" : date.strftime("%A")
    end

    def month(date)
      korean? ? "#{date.month}월" : date.strftime("%B")
    end

    def year_month(date)
      korean? ? "#{date.year}년 #{date.month}월" : date.strftime("%B %Y")
    end

    def day(date, with_year:)
      if korean?
        with_year ? "#{date.year}년 #{date.month}월 #{date.day}일" : "#{date.month}월 #{date.day}일 (#{weekdays[date.wday]})"
      else
        date.strftime(with_year ? "%b %-d, %Y" : "%a, %b %-d")
      end
    end

    # ---- 언어 고르기 ----

    def korean? = current == "ko"

    # 할 일 파일과 같은 폴더에 둔다.
    def path
      File.join(File.dirname(Todo.data_file), "settings.json")
    end

    # 설정이 없거나 깨졌으면 없는 것으로 본다. 다시 고르면 새로 쓴다.
    def saved
      settings = JSON.parse(File.read(path, encoding: "UTF-8"))
      settings["language"] if settings.is_a?(Hash)
    rescue SystemCallError, JSON::ParserError
      nil
    end

    def system_language
      unless Gem.win_platform?
        locale = ENV.values_at("LC_ALL", "LC_MESSAGES", "LANG").compact.first.to_s
        return locale.start_with?("ko") ? "ko" : "en"
      end

      require "fiddle"
      language = Fiddle::Function.new(Fiddle.dlopen("kernel32.dll")["GetUserDefaultUILanguage"], [], -Fiddle::TYPE_SHORT).call
      language & 0x3ff == 0x12 ? "ko" : "en" # 아래 10비트가 언어, 0x12가 한국어
    end
  end
end
