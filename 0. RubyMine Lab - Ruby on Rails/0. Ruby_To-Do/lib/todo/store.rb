# frozen_string_literal: true

require "fileutils"
require "json"

module Todo
  Task = Struct.new(:id, :title, :priority, :done, :due, :note, keyword_init: true) do
    def due_date
      Date.iso8601(due) if due
    end

    def overdue?(today = Date.today)
      !done && !due.nil? && due_date < today
    end
  end

  # 할 일을 JSON 파일 하나에 저장한다. 화면(CLI, GUI)은 전혀 모른다.
  class Store
    PRIORITIES = %w[high normal low].freeze

    # 예: {"high" => "높음", ...}
    def self.priority_labels
      PRIORITIES.to_h { |priority| [priority, Todo.t(priority.to_sym)] }
    end

    attr_reader :path

    def initialize(path)
      @path = path
    end

    def all
      return [] unless File.exist?(path)

      JSON.parse(File.read(path, encoding: "UTF-8")).map { |row| load_task(row) }
    rescue JSON::ParserError, ArgumentError, NoMethodError, TypeError
      # 빈 목록으로 취급하면 다음 저장 때 원본을 덮어쓰게 되므로 멈춘다.
      raise Error, Todo.t(:bad_file, path: path)
    rescue SystemCallError => e
      raise Error, Todo.t(:cannot_open, reason: e.message)
    end

    # due는 Date 또는 nil
    def add(title, priority: "normal", due: nil, note: "")
      tasks = all
      task = Task.new(id: next_id(tasks), done: false)
      assign(task, title: title, priority: priority, due: due, note: note)
      save(tasks << task)
      task
    end

    def update(id, **attributes)
      tasks = all
      task = pick(tasks, [id]).first
      assign(task, **attributes)
      save(tasks)
      task
    end

    def complete(ids, done: true)
      tasks = all
      picked = pick(tasks, ids)
      picked.each { |task| task.done = done }
      save(tasks)
      picked
    end

    def remove(ids)
      tasks = all
      picked = pick(tasks, ids)
      save(tasks - picked)
      picked
    end

    # 지운 할 일을 되살린다. 그사이 번호가 쓰였으면 새 번호를 준다.
    def restore(removed)
      tasks = all
      removed.each do |task|
        taken = tasks.any? { |other| other.id == task.id }
        tasks << (taken ? Task.new(**task.to_h, id: next_id(tasks)) : task)
      end
      save(tasks.sort_by(&:id))
    end

    def find(ids)
      pick(all, ids)
    end

    private

    def load_task(row)
      task = Task.new(**row.transform_keys(&:to_sym))
      valid = task.id.is_a?(Integer) && task.title.is_a?(String) && PRIORITIES.include?(task.priority)
      raise ArgumentError unless valid

      task.due_date # 날짜 형식이 아니면 여기서 ArgumentError
      task.note ||= ""
      task
    end

    def assign(task, **attributes)
      attributes.each do |name, value|
        task[name] =
          case name
          when :title then clean_title(value)
          when :priority then check_priority(value)
          when :due then value&.iso8601
          when :note then value.to_s.strip
          end
      end
    end

    def clean_title(title)
      # 여러 줄을 붙여 넣어도 목록 한 줄에 들어가게 한다.
      title = title.to_s.split.join(" ")
      raise Error, Todo.t(:title_required) if title.empty?

      title
    end

    def check_priority(priority)
      return priority if PRIORITIES.include?(priority)

      raise Error, Todo.t(:bad_priority, choices: PRIORITIES.join(", "))
    end

    def next_id(tasks)
      (tasks.map(&:id).max || 0) + 1
    end

    # 번호가 하나라도 잘못되면 아무것도 바꾸지 않는다.
    def pick(tasks, ids)
      raise Error, Todo.t(:id_required) if ids.empty?

      ids.uniq.map do |id|
        number = Integer(id, exception: false)
        tasks.find { |task| task.id == number } || raise(Error, Todo.t(:unknown_id, id: id))
      end.uniq
    end

    # 쓰는 도중 멈춰도 원본이 남도록 임시 파일에 쓴 뒤 바꿔치기한다.
    def save(tasks)
      FileUtils.mkdir_p(File.dirname(path))
      tmp = "#{path}.#{Process.pid}.tmp"
      File.write(tmp, JSON.pretty_generate(tasks.map(&:to_h)), encoding: "UTF-8")
      replace(tmp)
    rescue SystemCallError => e
      FileUtils.rm_f(tmp) if tmp
      raise Error, Todo.t(:cannot_save, reason: e.message)
    end

    # OneDrive나 백신이 파일을 잠깐 잡고 있을 수 있어 조금 기다렸다 다시 한다.
    def replace(tmp, tries: 5)
      File.rename(tmp, path)
    rescue Errno::EACCES
      raise if (tries -= 1).zero?

      sleep 0.1
      retry
    end
  end
end
