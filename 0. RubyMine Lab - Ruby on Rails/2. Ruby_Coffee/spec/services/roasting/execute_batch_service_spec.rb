require "rails_helper"

RSpec.describe Roasting::ExecuteBatchService do
  let(:green_bean_lot) { create(:green_bean_lot, remaining_weight_kg: 50.0) }
  let(:profile) do
    RoastProfile.new(level: :medium, drop_temp_celsius: 214.0, development_time_ratio: 18.0)
  end
  let(:roasted_at) { Time.zone.parse("2026-12-20 10:00:00") }

  subject(:result) do
    described_class.new(
      green_bean_lot: green_bean_lot,
      target_weight_kg: 15.0,
      profile: profile,
      roasted_at: roasted_at
    ).call
  end

  describe "#call" do
    context "with a valid roast request" do
      it "succeeds and creates a batch with the 16% moisture loss applied" do
        expect { result }.to change(RoastingBatch, :count).by(1)

        expect(result.success?).to be(true)
        expect(result.error).to be_nil

        batch = result.batch
        expect(batch.input_weight_kg).to eq(15.0)
        expect(batch.yield_weight_kg).to eq(12.6) # 15.0 * (1 - 0.16)
        expect(batch.degassed_at).to eq(roasted_at + 5.days)
        expect(batch).to be_resting
      end

      it "deducts the exact amount of green bean stock" do
        expect { result }.to change { green_bean_lot.reload.remaining_weight_kg }.from(50.0).to(35.0)
      end

      it "schedules the notification job for when degassing ends" do
        expect { result }.to have_enqueued_job(Roasting::NotifyDegassingReadyJob)
          .at(roasted_at + 5.days)
      end
    end

    context "when there is not enough green bean stock" do
      let(:green_bean_lot) { create(:green_bean_lot, :low_stock) } # 5.0kg

      it "fails without changing the stock or scheduling a job" do
        expect { result }
          .to not_change(RoastingBatch, :count)
          .and not_have_enqueued_job(Roasting::NotifyDegassingReadyJob)

        expect(result.success?).to be(false)
        expect(result.error).to eq("Not enough green beans in stock.")
        expect(green_bean_lot.reload.remaining_weight_kg).to eq(5.0)
      end
    end

    context "when the drop temperature is outside the range of the roast level" do
      let(:profile) do
        RoastProfile.new(level: :light, drop_temp_celsius: 225.0, development_time_ratio: 15.0)
      end

      it "fails without touching the database" do
        expect { result }.not_to change(RoastingBatch, :count)
        expect(result.success?).to be(false)
        expect(result.error).to include("Drop temperature is out of range")
      end
    end
  end
end
