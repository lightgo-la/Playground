# frozen_string_literal: true

ENV["TODO_LANG"] = "ko" # PC 언어와 상관없이 같은 결과가 나오게 한다.

require "minitest/autorun"
require "open3"
require "rbconfig"
require "tmpdir"
require "tty/prompt/test"
require_relative "../lib/todo"
require_relative "../lib/todo/interactive"
require_relative "../lib/todo/listing"

class TodoTest < Minitest::Test
  def setup
    @dir = Dir.mktmpdir
    @path = File.join(@dir, "tasks.json")
    @store = Todo::Store.new(@path)
    ENV["TODO_FILE"] = @path # 언어 설정도 이 폴더에 저장되어 실제 설정을 건드리지 않는다.
  end

  def teardown
    ENV.delete("TODO_FILE")
    FileUtils.remove_entry(@dir)
  end

  # 블록 안에서만 다른 언어를 쓴다.
  def in_language(code)
    before = Todo::Lang.current
    Todo::Lang.instance_variable_set(:@current, code)
    yield
  ensure
    Todo::Lang.instance_variable_set(:@current, before)
  end
end
