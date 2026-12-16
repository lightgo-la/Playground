# frozen_string_literal: true

require "thor"
require_relative "../todo"
require_relative "interactive"

module Todo
  # Thor 방식: 클래스 하나에 메서드 하나가 명령 하나
  class ThorCLI < Thor
    # 없으면 오타 난 옵션이 그대로 제목에 섞여 들어간다.
    check_unknown_options!

    def self.exit_on_failure? = true

    # Thor는 "add --help"의 --help를 제목으로 넘기므로 "help add"로 바꿔 준다.
    def self.start(given_args = ARGV, config = {})
      command, *rest = given_args
      wants_help = rest.take_while { |arg| arg != "--" }.intersect?(%w[-h --help])
      super(wants_help ? ["help", command] : given_args, config)
    end

    desc "add #{Todo.t(:arg_title)}", Todo.t(:help_add)
    option :priority, aliases: "-p", default: "normal", enum: Store::PRIORITIES, desc: Todo.t(:priority)
    option :due, aliases: "-d", desc: Todo.t(:help_due)
    def add(*title)
      task = Todo.store.add(title.join(" "), priority: options[:priority], due: Due.parse(options[:due]))
      say Todo.t(:cli_added, what: "#{task.id}. #{task.title}")
    end

    desc "list", Todo.t(:help_list)
    option :pending, type: :boolean, default: false, desc: Todo.t(:help_pending)
    def list
      tasks = Todo.store.all
      tasks = tasks.reject(&:done) if options[:pending]
      say View.table(tasks)
    end

    desc "done #{Todo.t(:arg_ids)}...", Todo.t(:help_done)
    def done(*ids)
      Todo.store.complete(ids).each { |task| say Todo.t(:cli_completed, what: "#{task.id}. #{task.title}") }
    end

    desc "remove #{Todo.t(:arg_ids)}...", Todo.t(:help_remove)
    option :yes, aliases: "-y", type: :boolean, default: false, desc: Todo.t(:help_yes)
    def remove(*ids)
      store = Todo.store
      tasks = store.find(ids)
      unless options[:yes]
        Interactive.require_terminal!
        return say(Todo.t(:cli_canceled)) unless Interactive.new(store).confirm_removal?(tasks)
      end
      store.remove(ids).each { |task| say Todo.t(:cli_removed, what: "#{task.id}. #{task.title}") }
    end

    desc "menu", Todo.t(:help_menu)
    def menu
      Interactive.require_terminal!
      Interactive.new(Todo.store).menu
    end

    desc "lang [#{Lang::NAMES.keys.join('|')}]", Todo.t(:help_lang)
    def lang(code = nil)
      Lang.use(code) if code
      say Todo.t(:cli_language, name: Lang::NAMES.fetch(Lang.current))
    end
  end
end
