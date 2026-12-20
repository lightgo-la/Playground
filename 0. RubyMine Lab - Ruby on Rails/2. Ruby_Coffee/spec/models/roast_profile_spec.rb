require "spec_helper"
require_relative "../../app/models/roast_profile"

RSpec.describe RoastProfile do
  let(:valid_attributes) do
    { level: :light, drop_temp_celsius: 200.5, development_time_ratio: 15.0 }
  end

  describe "#initialize" do
    it "creates a frozen object from valid attributes" do
      profile = described_class.new(**valid_attributes)

      expect(profile).to be_frozen
      expect(profile.label).to eq("Light")
    end

    it "raises ArgumentError for an unknown roast level" do
      expect {
        described_class.new(**valid_attributes, level: :burnt)
      }.to raise_error(ArgumentError, /Unknown roast level/)
    end

    it "raises ArgumentError when DTR is outside 0 to 100" do
      expect {
        described_class.new(**valid_attributes, development_time_ratio: 120)
      }.to raise_error(ArgumentError, /DTR must be between 0 and 100/)
    end
  end

  describe "#valid_drop_temp?" do
    it "returns true within the range of the roast level" do
      profile = described_class.new(level: :medium, drop_temp_celsius: 215.0, development_time_ratio: 18.0)
      expect(profile).to be_valid_drop_temp
    end

    it "returns false outside the range of the roast level" do
      profile = described_class.new(level: :light, drop_temp_celsius: 220.0, development_time_ratio: 18.0)
      expect(profile).not_to be_valid_drop_temp
    end
  end

  describe "#==" do
    it "treats objects with the same attributes as equal" do
      profile_a = described_class.new(**valid_attributes)
      profile_b = described_class.new(**valid_attributes)

      expect(profile_a).to eq(profile_b)
      expect(profile_a.object_id).not_to eq(profile_b.object_id)
    end
  end
end
