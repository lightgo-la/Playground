# frozen_string_literal: true

require "tty-prompt"
require_relative "view"

module Todo
  # tty-prompt로 만든 대화형 화면
  class Interactive
    def self.require_terminal!
      return if $stdin.tty? && $stdout.tty?

      raise Error, Todo.t(:terminal_only)
    end

    def initialize(store, prompt: TTY::Prompt.new)
      @store = store
      @prompt = prompt
    end

    def menu
      loop do
        @prompt.say View.table(@store.all)
        case @prompt.select(Todo.t(:what_next), menu_choices, help: Todo.t(:select_help), show_help: :always)
        when :add then add
        when :complete then complete
        when :remove then remove
        when :quit then break
        end
      end
    end

    def confirm_removal?(tasks)
      @prompt.say tasks.map { |task| "  #{task.id}. #{task.title}" }.join("\n")
      @prompt.no?(Todo.t(:confirm_removal, count: tasks.size)) == false
    end

    private

    def menu_choices
      { add: :add, menu_complete: :complete, delete: :remove, quit: :quit }.transform_keys { |key| Todo.t(key) }
    end

    def add
      title = ask_text(Todo.t(:ask_title))
      return @prompt.warn(Todo.t(:empty_title)) if title.empty?

      choices = Store.priority_labels.invert
      priority = @prompt.select(Todo.t(:priority), choices, default: 2, help: Todo.t(:select_help))
      @prompt.ok Todo.t(:cli_added, what: @store.add(title, priority: priority).title)
    end

    def complete
      ids = pick_ids(Todo.t(:pick_done), @store.all.reject(&:done))
      @prompt.ok Todo.t(:cli_completed, what: titles(@store.complete(ids))) if ids.any?
    end

    def remove
      ids = pick_ids(Todo.t(:pick_removed), @store.all)
      return if ids.empty? || !confirm_removal?(@store.find(ids))

      @prompt.ok Todo.t(:cli_removed, what: titles(@store.remove(ids)))
    end

    def titles(tasks)
      tasks.map(&:title).join(", ")
    end

    def pick_ids(question, tasks)
      if tasks.empty?
        @prompt.warn Todo.t(:nothing_to_pick)
        return []
      end

      choices = tasks.map { |task| { name: "#{task.id}. #{task.title}", value: task.id } }
      @prompt.multi_select(question, choices, help: Todo.t(:multi_help), show_help: :always)
    end

    # prompt.ask는 Windows에서 키를 1바이트씩 읽어 한글을 깨뜨린다.
    # 줄 단위(raw: false)로 읽으면 한글이 온전하다.
    def ask_text(label)
      @prompt.reader.read_line(label, raw: false).to_s.strip
    end
  end
end
