require "rails_helper"

RSpec.describe User, type: :model do
  it "treats addresses that differ only in case or spaces as the same user" do
    create(:user, email_address: " Owner@Example.com ")

    expect(build(:user, email_address: "owner@example.com")).not_to be_valid
  end

  it "requires a password of at least 12 characters" do
    expect(build(:user, password: "a" * 11)).not_to be_valid
    expect(build(:user, password: "a" * 12)).to be_valid
  end
end
