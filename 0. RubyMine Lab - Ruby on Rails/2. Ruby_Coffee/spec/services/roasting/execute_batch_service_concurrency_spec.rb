require "rails_helper"

RSpec.describe Roasting::ExecuteBatchService, "run concurrently" do
  self.use_transactional_tests = false # the threads must see committed data

  after do
    RoastingBatch.delete_all
    GreenBeanLot.delete_all
  end

  it "lets exactly one of two requests succeed when only one batch worth of stock is left" do
    lot_id = create(:green_bean_lot, remaining_weight_kg: 20.0).id
    profile = RoastProfile.new(level: :medium, drop_temp_celsius: 214.0, development_time_ratio: 18.0)
    both_loaded = Concurrent::CyclicBarrier.new(2)

    results = Array.new(2) {
      Thread.new do
        ActiveRecord::Base.connection_pool.with_connection do
          lot = GreenBeanLot.find(lot_id)
          both_loaded.wait(5)
          described_class.new(green_bean_lot: lot, target_weight_kg: 15.0, profile: profile).call
        end
      end
    }.map(&:value)

    expect(results.map(&:success?)).to contain_exactly(true, false)
    expect(RoastingBatch.count).to eq(1)
    expect(GreenBeanLot.find(lot_id).remaining_weight_kg).to eq(5.0)
  end
end
