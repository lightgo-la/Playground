require "rails_helper"

RSpec.describe BrewRecipe, type: :model do
  describe "brew method rules" do
    context "with an espresso recipe" do
      it "accepts the default recipe within the recommended ranges" do
        recipe = build(:brew_recipe)
        expect(recipe).to be_valid
      end

      it "rejects a ratio above 1:2.5" do
        recipe = build(:brew_recipe, water_to_coffee_ratio: 3.0)

        expect(recipe).not_to be_valid
        expect(recipe.errors[:water_to_coffee_ratio]).to include(a_string_matching(/recommended ratio/))
      end

      it "rejects a brew time under 25 seconds" do
        recipe = build(:brew_recipe, brew_time_sec: 18)

        expect(recipe).not_to be_valid
        expect(recipe.errors[:brew_time_sec]).to be_present
      end
    end

    context "with a v60_pourover recipe" do
      it "accepts a recipe within the recommended ranges" do
        recipe = build(:brew_recipe, :pourover)
        expect(recipe).to be_valid
      end

      it "rejects a water temperature outside 91 to 96°C" do
        recipe = build(:brew_recipe, :pourover, water_temp_celsius: 85)

        expect(recipe).not_to be_valid
        expect(recipe.errors[:water_temp_celsius]).to include(a_string_matching(/91\.\.96/))
      end
    end
  end
end
