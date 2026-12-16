# frozen_string_literal: true

require_relative "test_helper"

class TestStore < TodoTest
  def test_add_persists_korean_title
    @store.add("  우유 사기 ", priority: "high")

    task = Todo::Store.new(@path).all.first
    assert_equal [1, "우유 사기", "high", false, nil, ""], task.to_a
  end

  def test_add_rejects_blank_title_and_unknown_priority
    assert_raises(Todo::Error) { @store.add("   ") }
    assert_raises(Todo::Error) { @store.add("x", priority: "urgent") }
    refute_path_exists @path
  end

  def test_complete_changes_nothing_when_any_id_is_wrong
    @store.add("하나")

    assert_raises(Todo::Error) { @store.complete(%w[1 99]) }
    refute @store.all.first.done
  end

  def test_remove_accepts_several_ids
    3.times { |i| @store.add("일 #{i}") }
    @store.remove(%w[1 3])

    assert_equal [2], @store.all.map(&:id)
  end

  def test_reads_files_written_before_due_and_note_existed
    File.write(@path, '[{"id":1,"title":"옛 일","priority":"normal","done":false}]')

    assert_equal [1, "옛 일", "normal", false, nil, ""], @store.all.first.to_a
  end

  def test_packaged_exe_saves_in_the_user_folder
    ENV.delete("TODO_FILE")
    assert_equal File.join(Todo::ROOT, "data", "tasks.json"), Todo.data_file

    ENV["OCRAN_EXECUTABLE"] = "C:/Todo.exe"
    assert_equal File.join(ENV.fetch("APPDATA"), "yhlee", "Todo", "tasks.json"), Todo.data_file
  ensure
    ENV.delete("OCRAN_EXECUTABLE")
  end

  def test_damaged_file_is_reported_and_kept
    ["{깨짐", '{"a":1}', "[1]", '[{"unknown":1}]', '[{"id":1,"title":"a","priority":"low","due":"언젠가"}]'].each do |content|
      File.write(@path, content)

      assert_raises(Todo::Error, content) { @store.add("새 일") }
      assert_equal content, File.read(@path, encoding: "UTF-8")
    end
  end
end
