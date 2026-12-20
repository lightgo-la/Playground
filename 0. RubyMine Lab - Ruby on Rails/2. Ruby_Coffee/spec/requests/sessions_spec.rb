require "rails_helper"

RSpec.describe "Signing in", type: :request do
  let!(:user) { create(:user) }

  it "sends visitors to the sign-in screen and back to the page they asked for" do
    get brew_recipes_path
    expect(response).to redirect_to(new_session_path)

    sign_in(user)
    expect(response).to redirect_to(brew_recipes_url)
  end

  it "does not let visitors change anything" do
    lot = create(:green_bean_lot)

    post green_bean_lots_path, params: { green_bean_lot: { origin_name: "Anonymous", remaining_weight_kg: "1" } }
    patch green_bean_lot_path(lot), params: { green_bean_lot: { origin_name: "Anonymous" } }
    delete green_bean_lot_path(lot)

    expect(response).to redirect_to(new_session_path)
    expect(GreenBeanLot.pluck(:origin_name)).to eq([ lot.origin_name ])
  end

  it "does not fail on an address too long for the cookie" do
    get brew_recipes_path(filter: "a" * 5_000)
    expect(response).to redirect_to(new_session_path)
  end

  it "rejects a wrong password" do
    post session_path, params: { email_address: user.email_address, password: "wrong" }
    follow_redirect!

    expect(response.body).to include("Wrong email address or password.", 'type="password"')
    expect(Session.count).to eq(0)
  end

  it "signs out" do
    sign_in(user)
    delete session_path

    get root_path
    expect(response).to redirect_to(new_session_path)
  end
end
