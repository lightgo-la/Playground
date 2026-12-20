class CreateBrewRecipes < ActiveRecord::Migration[8.1]
  def change
    create_table :brew_recipes do |t|
      t.string :name, null: false
      t.string :brew_method, null: false
      t.decimal :water_to_coffee_ratio, precision: 4, scale: 2, null: false
      t.decimal :water_temp_celsius, precision: 4, scale: 1, null: false
      t.integer :brew_time_sec, null: false
      t.string :grind_size, null: false

      t.timestamps
    end
  end
end
