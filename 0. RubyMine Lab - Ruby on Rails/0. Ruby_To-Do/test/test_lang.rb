# frozen_string_literal: true

require_relative "test_helper"

class TestLang < TodoTest
  def test_every_language_has_the_same_texts_and_placeholders
    shapes = Todo::Lang::TEXTS.transform_values do |texts|
      texts.transform_values { |text| [*text].last.scan(/%\{(\w+)\}/).flatten.sort }
    end
    shapes.each_value { |shape| assert_equal shapes["ko"], shape }
    assert_equal Todo::Lang::NAMES.keys, Todo::Lang::TEXTS.keys
  end

  def test_every_text_used_in_the_code_exists_and_none_is_left_over
    # lang.rb는 문구 표를 뺀 뒷부분만 본다.
    code = Dir[File.join(Todo::ROOT, "lib/**/*.rb")].map { |file| File.read(file, encoding: "UTF-8").split("}.freeze\n\n    WEEKDAYS").last }.join
    Todo::Lang::TEXTS["ko"].each_key do |key|
      name = key.to_s.sub(/\A(filter|title|group)_(?!required)\w+/, '\1_').delete_suffix("_hint")
      assert_match(/\b#{name}/, code, "#{key}를 쓰는 곳이 없음")
    end
    code.scan(/(?:Todo\.|\s)t\(:(\w+)/).flatten.each { |key| assert Todo::Lang::TEXTS["ko"].key?(key.to_sym), key }
  end

  def test_singular_and_plural
    in_language("en") do
      assert_equal ["1 task left", "0 tasks left"], [1, 0].map { |count| Todo.t(:remaining, count: count) }
    end
  end

  def test_values_may_contain_percent_signs
    assert_equal "추가: 100% %{what}", Todo.t(:cli_added, what: "100% %{what}")
  end

  def test_damaged_settings_are_ignored
    ["{깨짐", "[]", "3", '{"language":"fr"}'].each do |content|
      File.write(File.join(@dir, "settings.json"), content)
      refute_includes %w[ko en], Todo::Lang.saved
    end
  end
end
