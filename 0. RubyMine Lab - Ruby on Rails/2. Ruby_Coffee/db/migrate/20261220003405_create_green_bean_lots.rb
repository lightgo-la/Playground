class CreateGreenBeanLots < ActiveRecord::Migration[8.1]
  def change
    create_table :green_bean_lots do |t|
      t.string :origin_name, null: false
      t.decimal :remaining_weight_kg, precision: 8, scale: 3, null: false
      t.decimal :cupping_score, precision: 5, scale: 2

      t.timestamps

      t.check_constraint "remaining_weight_kg >= 0", name: "green_bean_lots_remaining_weight_non_negative"
    end
  end
end
