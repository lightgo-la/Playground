class BrewRecipesController < ApplicationController
  before_action :set_recipe, only: %i[ edit update destroy ]

  def index
    @recipes = BrewRecipe.order(:brew_method, :name).load
  end

  def new
    @recipe = BrewRecipe.new
  end

  def create
    @recipe = BrewRecipe.new(recipe_params)

    if @recipe.save
      redirect_to brew_recipes_path, notice: "Created #{@recipe.name}."
    else
      render :new, status: :unprocessable_content
    end
  end

  def edit
  end

  def update
    if @recipe.update(recipe_params)
      redirect_to brew_recipes_path, notice: "Saved #{@recipe.name}."
    else
      render :edit, status: :unprocessable_content
    end
  end

  def destroy
    @recipe.destroy!
    redirect_to brew_recipes_path, notice: "Deleted #{@recipe.name}.", status: :see_other
  end

  private

  def set_recipe
    @recipe = BrewRecipe.find(params.expect(:id))
  end

  def recipe_params
    params.expect(brew_recipe: %i[
      name brew_method water_to_coffee_ratio water_temp_celsius brew_time_sec grind_size
    ])
  end
end
