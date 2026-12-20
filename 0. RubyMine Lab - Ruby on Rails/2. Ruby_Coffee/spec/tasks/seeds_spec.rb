require "rails_helper"

RSpec.describe "db/seeds.rb" do
  it "adds nothing outside development, because db:prepare also runs it in production" do
    allow(Rails.env).to receive(:development?).and_return(false)

    expect { Rails.application.load_seed }.to not_change(GreenBeanLot, :count).and not_change(User, :count)
  end
end
