# frozen_string_literal: true

module Todo
  # 사용자에게 메시지만 보여 주면 되는 오류
  class Error < StandardError; end

  ROOT = File.expand_path("..", __dir__)

  def self.data_file
    ENV.fetch("TODO_FILE") { File.join(data_dir, "tasks.json") }
  end

  # 단일 exe는 실행할 때마다 임시 폴더에 풀렸다가 지워지므로 사용자 폴더에 저장한다.
  def self.data_dir
    packaged? ? File.join(ENV.fetch("APPDATA"), "yhlee", "Todo") : File.join(ROOT, "data")
  end

  # ocran으로 만든 exe가 실행할 때 넣어 주는 환경 변수
  def self.packaged?
    ENV.key?("OCRAN_EXECUTABLE")
  end

  def self.store
    Store.new(data_file)
  end

  # 현재 언어로 된 글. 예: Todo.t(:several, count: 3)
  def self.t(key, **values)
    Lang.text(key, **values)
  end

  # 두 CLI 실행 파일이 함께 쓰는 오류 처리
  def self.run
    yield
  rescue Error => e
    warn t(:error, message: e.message)
    exit 1
  rescue Interrupt
    warn "\n#{t(:interrupted)}"
    exit 130
  end
end

require_relative "todo/lang"
require_relative "todo/due"
require_relative "todo/store"
