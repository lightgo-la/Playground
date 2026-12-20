require "rails_helper"

RSpec.describe "Green bean screens", type: :request do
  before { sign_in }

  it "shows the roast link only for green beans in stock" do
    stocked = create(:green_bean_lot)
    empty = create(:green_bean_lot, origin_name: "Sold Out Lot", remaining_weight_kg: 0)

    get root_path

    expect(response.body).to include("Ethiopia Washed G1", "Sold Out Lot", "50 kg")
    expect(response.body).to include(new_roasting_batch_path(green_bean_lot_id: stocked))
    expect(response.body).not_to include(new_roasting_batch_path(green_bean_lot_id: empty))
  end

  it "adds green beans" do
    post green_bean_lots_path, params: { green_bean_lot: { origin_name: "Kenya AA", remaining_weight_kg: "30.5", cupping_score: "" } }

    expect(response).to redirect_to(green_bean_lots_path)
    expect(GreenBeanLot.last).to have_attributes(origin_name: "Kenya AA", remaining_weight_kg: 30.5, cupping_score: nil)
  end

  it "shows errors instead of saving invalid input" do
    expect {
      post green_bean_lots_path, params: { green_bean_lot: { origin_name: "", remaining_weight_kg: "-1", cupping_score: "101" } }
    }.not_to change(GreenBeanLot, :count)

    expect(response).to have_http_status(:unprocessable_content)
    expect(response.body).to include("Origin name can&#39;t be blank", "Stock must be greater than or equal to 0", "Cupping score must be in 0..100")
  end

  {
    "a name long enough to overflow the cookie" => [ { origin_name: "A" * 200_000 }, "Origin name is too long" ],
    "more stock than the column holds" => [ { remaining_weight_kg: "100000" }, "Stock must be less than or equal to 99999.999" ],
    "infinite stock" => [ { remaining_weight_kg: "1e400" }, "Stock must be less than or equal to 99999.999" ]
  }.each do |situation, (changes, message)|
    it "rejects #{situation}" do
      expect {
        post green_bean_lots_path, params: { green_bean_lot: { origin_name: "Kenya AA", remaining_weight_kg: "30" }.merge(changes) }
      }.not_to change(GreenBeanLot, :count)

      expect(response).to have_http_status(:unprocessable_content)
      expect(response.body).to include(message)
    end
  end

  it "does not overwrite stock used by a roast during the edit" do
    lot = create(:green_bean_lot)
    opened_version = lot.lock_version
    lot.update!(remaining_weight_kg: 35)

    patch green_bean_lot_path(lot), params: { green_bean_lot: { remaining_weight_kg: "50", lock_version: opened_version } }

    expect(response).to have_http_status(:conflict)
    expect(response.body).to include("These values changed while you were editing", 'value="35"')
    expect(lot.reload.remaining_weight_kg).to eq(35)
  end

  it "does not delete green beans with recorded roasts" do
    used = create(:roasting_batch).green_bean_lot
    unused = create(:green_bean_lot)

    delete green_bean_lot_path(used)
    expect(flash[:alert]).to include("cannot be deleted")

    delete green_bean_lot_path(unused)
    expect(GreenBeanLot.all).to contain_exactly(used)
  end
end
