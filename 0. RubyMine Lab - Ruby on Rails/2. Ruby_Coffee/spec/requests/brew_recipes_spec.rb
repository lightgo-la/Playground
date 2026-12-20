require "rails_helper"

RSpec.describe "Brew recipe screens", type: :request do
  before { sign_in }

  it "shows recipes in readable units" do
    create(:brew_recipe, :pourover, brew_time_sec: 190)

    get brew_recipes_path

    expect(response.body).to include("Morning Pour-over", "<td data-label=\"Method\">Pour-over", "1:15.5", "93°C", "3 min 10 sec", "Medium fine")
  end

  it "creates a recipe" do
    post brew_recipes_path, params: { brew_recipe: attributes_for(:brew_recipe) }

    expect(response).to redirect_to(brew_recipes_path)
    expect(BrewRecipe.last.name).to eq("Standard Espresso")
  end

  it "shows the reason instead of saving outside the recommended ranges" do
    expect {
      post brew_recipes_path, params: { brew_recipe: attributes_for(:brew_recipe, water_to_coffee_ratio: 3) }
    }.not_to change(BrewRecipe, :count)

    expect(response).to have_http_status(:unprocessable_content)
    expect(response.body).to include("Brew ratio is outside the recommended ratio (1.5..2.5)")
  end

  it "updates and deletes a recipe" do
    recipe = create(:brew_recipe)

    patch brew_recipe_path(recipe), params: { brew_recipe: { name: "Strong Espresso" } }
    expect(recipe.reload.name).to eq("Strong Espresso")

    delete brew_recipe_path(recipe)
    expect(BrewRecipe.exists?(recipe.id)).to be(false)
  end
end
