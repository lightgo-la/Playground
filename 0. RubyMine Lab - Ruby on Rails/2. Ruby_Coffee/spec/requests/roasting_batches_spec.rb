require "rails_helper"

RSpec.describe "Roast screens", type: :request do
  let(:lot) { create(:green_bean_lot) }
  let(:valid_params) do
    { green_bean_lot_id: lot.id, target_weight_kg: "15", roast_level: "medium", drop_temp_celsius: "214",
      development_time_ratio: "18", roasted_at: "2026-12-20T10:00" }
  end

  before do
    travel_to Time.utc(2026, 12, 20, 3)
    sign_in
  end

  def submit(**changes)
    post roasting_batches_path, params: { roasting_form: valid_params.merge(changes) }
  end

  describe "GET /roasting_batches" do
    it "separates batches that finished degassing from those still degassing" do
      create(:roasting_batch, green_bean_lot: create(:green_bean_lot, origin_name: "Finished Lot"), roasted_at: 8.days.ago, degassed_at: 1.day.ago)
      create(:roasting_batch, green_bean_lot: create(:green_bean_lot, origin_name: "Resting Lot"))

      get roasting_batches_path

      ready, resting = response.body.split("<h2>Degassing</h2>")
      expect(ready).to include("Finished Lot")
      expect(resting).to include("Resting Lot", "7 days left")
      expect(resting).not_to include("Finished Lot")
    end

    it "pages through the finished batches, newest first" do
      stub_const("RoastingBatchesController::PER_PAGE", 2)
      lot = create(:green_bean_lot)
      [ 10, 20, 30 ].each { |weight| create(:roasting_batch, green_bean_lot: lot, input_weight_kg: weight, degassed_at: weight.days.ago) }

      get roasting_batches_path
      expect(response.body).to include("10 kg", "20 kg", "Older")
      expect(response.body).not_to include("30 kg", "Newer")

      get roasting_batches_path(page: 2)
      expect(response.body).to include("30 kg", "Newer")
      expect(response.body).not_to include("20 kg", "Older")
    end

    it "treats an invalid page as the first one" do
      create(:roasting_batch, degassed_at: 1.day.ago)

      [ "abc", "-1", [ "2" ], { a: 1 } ].each do |page|
        get roasting_batches_path(page: page)
        expect(response.body).to include("Ethiopia Washed G1")
      end
    end
  end

  describe "GET /roasting_batches/new" do
    it "preselects the green beans chosen on the stock screen" do
      get new_roasting_batch_path(green_bean_lot_id: lot)
      expect(response.body).to match(/<option[^>]*selected="selected"[^>]*>Ethiopia Washed G1 \(50 kg\)/)
    end

    it "points to adding green beans when there are none to roast" do
      get new_roasting_batch_path
      expect(response.body).to include("There are no green beans in stock to roast")
    end
  end

  describe "POST /roasting_batches" do
    it "creates a batch, reading the entered time as Seoul time" do
      submit

      expect(response).to redirect_to(roasting_batches_path)
      expect(RoastingBatch.last).to have_attributes(
        yield_weight_kg: 12.6,
        roasted_at: Time.utc(2026, 12, 20, 1, 0),
        degassed_at: Time.utc(2026, 12, 25, 1, 0)
      )
      expect(lot.reload.remaining_weight_kg).to eq(35)
    end

    {
      "the input exceeds the stock" => [ { target_weight_kg: "51" }, "Not enough green beans in stock." ],
      "the drop temperature is out of range" => [ { drop_temp_celsius: "225" }, "Drop temperature is out of range" ],
      "DTR is not a number" => [ { development_time_ratio: "abc" }, "Development time ratio is not a number" ],
      "DTR is out of range" => [ { development_time_ratio: "120" }, "Development time ratio must be in 0..100" ],
      "the drop temperature is infinite" => [ { drop_temp_celsius: "1e400" }, "Drop temperature must be in 0..500" ],
      "the input is infinite" => [ { target_weight_kg: "1e400" }, "Input weight must be less than or equal to 99999.999" ],
      "the roast is in the future" => [ { roasted_at: "2026-12-20T12:11" }, "Roasted at must be within the past year" ],
      "the roast is too long ago" => [ { roasted_at: "0001-01-01T00:00" }, "Roasted at must be within the past year" ],
      "the roast level is unknown" => [ { roast_level: "burnt" }, "Roast level must be chosen from the list" ],
      "the green beans do not exist" => [ { green_bean_lot_id: 0 }, "Green beans must be chosen from the list" ],
      "the time cannot be parsed" => [ { roasted_at: "2026-13-45T99:00" }, "Roasted at can&#39;t be blank" ]
    }.each do |situation, (changes, message)|
      it "shows the reason instead of saving when #{situation}" do
        lot
        expect { submit(**changes) }.not_to change(RoastingBatch, :count)

        expect(response).to have_http_status(:unprocessable_content)
        expect(response.body).to include(message)
        expect(lot.reload.remaining_weight_kg).to eq(50)
      end
    end
  end
end
