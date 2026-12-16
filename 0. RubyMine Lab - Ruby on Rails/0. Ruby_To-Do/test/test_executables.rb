# frozen_string_literal: true

require_relative "test_helper"

# 두 실행 파일이 똑같이 동작하는지 실제 프로세스로 확인한다.
class TestExecutables < TodoTest
  %w[todo-thor todo-dry].each do |name|
    define_method("test_#{name}_lifecycle") do
      assert_equal [0, "추가: 1. 우유 사기\n"], run_cli(name, "add", "우유", "사기", "-p", "high", "-d", "2030-01-05").first(2)
      assert_equal "2030-01-05", @store.all.first.due
      assert_equal [0, "완료: 1. 우유 사기\n"], run_cli(name, "done", "1").first(2)
      assert_equal [0, "할 일이 없습니다.\n"], run_cli(name, "list", "--pending").first(2)
      assert_equal [0, "삭제: 1. 우유 사기\n"], run_cli(name, "remove", "1", "-y").first(2)
      assert_empty @store.all
    end

    define_method("test_#{name}_bad_input_fails_without_saving") do
      [%w[add], %w[add x -p urgent], %w[add x --prioritty high], %w[add x -d 13-45], %w[done 9], %w[done], %w[bogus]].each do |args|
        status, _out, err = run_cli(name, *args)
        assert_equal 1, status, args.inspect
        refute_empty err, args.inspect
        refute_match(/\.rb:\d+/, err, args.inspect)
      end
      assert_empty @store.all
    end

    define_method("test_#{name}_help_option_shows_help") do
      status, out, = run_cli(name, "add", "--help")
      assert_equal 0, status
      assert_includes out, "--priority"
      assert_empty @store.all
    end

    define_method("test_#{name}_language_is_saved_and_used") do
      assert_equal [0, "Language: English\n"], run_cli(name, "lang", "en", language: nil).first(2)
      assert_equal [0, "Added: 1. milk\n"], run_cli(name, "add", "milk", language: nil).first(2)
      assert_includes run_cli(name, "add", "--help", language: nil)[1], "Add a task"
      assert_equal [0, "언어: 한국어\n"], run_cli(name, "lang").first(2)
      assert_equal 1, run_cli(name, "lang", "fr").first
    end

    define_method("test_#{name}_remove_without_terminal_is_refused") do
      @store.add("하나")
      assert_equal 1, run_cli(name, "remove", "1").first
      assert_equal 1, @store.all.size
    end
  end

  private

  # language가 nil이면 저장된 설정을 따른다.
  def run_cli(name, *args, language: "ko")
    script = File.join(Todo::ROOT, "bin", name)
    out, err, status = Open3.capture3({ "TODO_FILE" => @path, "TODO_LANG" => language }, RbConfig.ruby, script, *args)
    [status.exitstatus, out.force_encoding("UTF-8").gsub("\r\n", "\n"), err.force_encoding("UTF-8")]
  end
end
