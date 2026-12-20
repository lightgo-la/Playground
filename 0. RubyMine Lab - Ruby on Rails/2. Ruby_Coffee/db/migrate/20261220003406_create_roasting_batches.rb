class CreateRoastingBatches < ActiveRecord::Migration[8.1]
  def change
    create_table :roasting_batches do |t|
      t.references :green_bean_lot, null: false, foreign_key: true
      t.decimal :input_weight_kg, precision: 8, scale: 3, null: false
      t.decimal :yield_weight_kg, precision: 8, scale: 3, null: false
      t.string :roast_level, null: false
      t.decimal :drop_temp_celsius, precision: 4, scale: 1, null: false
      t.decimal :development_time_ratio, precision: 4, scale: 1, null: false
      t.datetime :roasted_at, null: false
      t.datetime :degassed_at, null: false
      t.string :status, null: false, default: "resting"

      t.timestamps
    end
  end
end
