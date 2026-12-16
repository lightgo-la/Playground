# frozen_string_literal: true

require_relative "test_helper"

class TestInteractive < TodoTest
  DOWN = "\e[B"

  def run_menu(keys)
    prompt = TTY::Prompt::Test.new
    prompt.input << keys
    prompt.input.rewind
    Todo::Interactive.new(@store, prompt: prompt).menu
    prompt.output.string
  end

  def test_add_then_quit
    run_menu("\r우유 사기\n\r#{DOWN * 3}\r")

    assert_equal [["우유 사기", "normal"]], @store.all.map { |t| [t.title, t.priority] }
  end

  def test_complete_selected_items
    @store.add("하나")
    @store.add("둘")
    run_menu("#{DOWN}\r#{DOWN} \r#{DOWN * 3}\r")

    assert_equal [false, true], @store.all.map(&:done)
  end

  def test_remove_needs_explicit_yes
    @store.add("하나")
    run_menu("#{DOWN * 2}\r \r\n#{DOWN * 3}\r")
    assert_equal 1, @store.all.size

    run_menu("#{DOWN * 2}\r \ry\n#{DOWN * 3}\r")
    assert_empty @store.all
  end
end
