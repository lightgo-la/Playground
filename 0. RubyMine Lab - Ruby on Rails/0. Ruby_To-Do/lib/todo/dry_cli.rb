# frozen_string_literal: true

require "dry/cli"
require_relative "../todo"
require_relative "interactive"

module Todo
  # dry-cli 방식: 명령 하나가 클래스 하나이고, 레지스트리에 이름을 등록한다
  module DryCLI
    extend Dry::CLI::Registry

    class Add < Dry::CLI::Command
      desc Todo.t(:help_add)
      argument :title, type: :array, required: true, desc: Todo.t(:title)
      option :priority, aliases: ["-p"], default: "normal", values: Store::PRIORITIES, desc: Todo.t(:priority)
      option :due, aliases: ["-d"], desc: Todo.t(:help_due)

      def call(title:, priority:, due: nil, **)
        task = Todo.store.add(title.join(" "), priority: priority, due: Due.parse(due))
        out.puts Todo.t(:cli_added, what: "#{task.id}. #{task.title}")
      end
    end

    class List < Dry::CLI::Command
      desc Todo.t(:help_list)
      option :pending, type: :flag, default: false, desc: Todo.t(:help_pending)

      def call(pending:, **)
        tasks = Todo.store.all
        tasks = tasks.reject(&:done) if pending
        out.puts View.table(tasks)
      end
    end

    class Done < Dry::CLI::Command
      desc Todo.t(:help_done)
      argument :ids, type: :array, required: true, desc: Todo.t(:arg_ids)

      def call(ids:, **)
        Todo.store.complete(ids).each { |task| out.puts Todo.t(:cli_completed, what: "#{task.id}. #{task.title}") }
      end
    end

    class Remove < Dry::CLI::Command
      desc Todo.t(:help_remove)
      argument :ids, type: :array, required: true, desc: Todo.t(:arg_ids)
      option :yes, aliases: ["-y"], type: :flag, default: false, desc: Todo.t(:help_yes)

      def call(ids:, yes:, **)
        store = Todo.store
        tasks = store.find(ids)
        unless yes
          Interactive.require_terminal!
          return out.puts(Todo.t(:cli_canceled)) unless Interactive.new(store).confirm_removal?(tasks)
        end
        store.remove(ids).each { |task| out.puts Todo.t(:cli_removed, what: "#{task.id}. #{task.title}") }
      end
    end

    class Menu < Dry::CLI::Command
      desc Todo.t(:help_menu)

      def call(**)
        Interactive.require_terminal!
        Interactive.new(Todo.store).menu
      end
    end

    class Language < Dry::CLI::Command
      desc Todo.t(:help_lang)
      # values:를 걸면 인자를 비웠을 때도 거절하므로 Lang.use에서 검사한다.
      argument :code, desc: "#{Todo.t(:arg_lang)} (#{Lang::NAMES.keys.join(', ')})"

      def call(code: nil, **)
        Lang.use(code) if code
        out.puts Todo.t(:cli_language, name: Lang::NAMES.fetch(Lang.current))
      end
    end

    register "add", Add
    register "list", List
    register "done", Done
    register "remove", Remove
    register "menu", Menu
    register "lang", Language
  end
end
