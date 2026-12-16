# frozen_string_literal: true

require_relative "test_helper"

class TestListing < TodoTest
  TODAY = Date.new(2026, 12, 15)

  def setup
    super
    @store.add("끝난 일", due: TODAY - 9)
    @store.complete([1])
    @store.add("마감 없음")
    @store.add("내일 보통", due: TODAY + 1, note: "Excel 첨부")
    @store.add("내일 중요", due: TODAY + 1, priority: "high")
    @store.add("지난 일", due: TODAY - 1)
    @listing = Todo::Listing.new(@store.all, today: TODAY)
  end

  def test_order_is_unfinished_then_due_then_priority
    assert_equal [5, 4, 3, 2, 1], @listing.rows.map(&:id)
  end

  def test_groups_keep_the_order_and_skip_empty_ones
    expected = { late: [5], upcoming: [4, 3], none: [2], done: [1] }
    assert_equal expected.to_a, @listing.groups.transform_values { |tasks| tasks.map(&:id) }.to_a
  end

  def test_filters_and_counts
    assert_equal [5], @listing.rows(filter: :today).map(&:id)
    assert_equal [1], @listing.rows(filter: :done).map(&:id)
    assert_equal({ all: 5, pending: 4, today: 1, done: 1 }, @listing.counts)
    assert_equal 20, @listing.percent_done
  end

  def test_search_covers_title_and_note_ignoring_case
    assert_equal [3], @listing.rows(query: "excel 내일").map(&:id)
    assert_empty @listing.rows(query: "없는 말")
  end
end
