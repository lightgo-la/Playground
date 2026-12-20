# This file is auto-generated from the current state of the database. Instead
# of editing this file, please use the migrations feature of Active Record to
# incrementally modify your database, and then regenerate this schema definition.
#
# This file is the source Rails uses to define your schema when running `bin/rails
# db:schema:load`. When creating a new database, `bin/rails db:schema:load` tends to
# be faster and is potentially less error prone than running all of your
# migrations from scratch. Old migrations may fail to apply correctly if those
# migrations use external dependencies or application code.
#
# It's strongly recommended that you check this file into your version control system.

ActiveRecord::Schema[8.1].define(version: 2026_12_20_015323) do
  create_table "brew_recipes", force: :cascade do |t|
    t.string "name", null: false
    t.string "brew_method", null: false
    t.decimal "water_to_coffee_ratio", precision: 4, scale: 2, null: false
    t.decimal "water_temp_celsius", precision: 4, scale: 1, null: false
    t.integer "brew_time_sec", null: false
    t.string "grind_size", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
  end

  create_table "green_bean_lots", force: :cascade do |t|
    t.string "origin_name", null: false
    t.decimal "remaining_weight_kg", precision: 8, scale: 3, null: false
    t.decimal "cupping_score", precision: 5, scale: 2
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.integer "lock_version", default: 0, null: false
    t.check_constraint "remaining_weight_kg >= 0", name: "green_bean_lots_remaining_weight_non_negative"
  end

  create_table "roasting_batches", force: :cascade do |t|
    t.integer "green_bean_lot_id", null: false
    t.decimal "input_weight_kg", precision: 8, scale: 3, null: false
    t.decimal "yield_weight_kg", precision: 8, scale: 3, null: false
    t.string "roast_level", null: false
    t.decimal "drop_temp_celsius", precision: 4, scale: 1, null: false
    t.decimal "development_time_ratio", precision: 4, scale: 1, null: false
    t.datetime "roasted_at", null: false
    t.datetime "degassed_at", null: false
    t.string "status", default: "resting", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["degassed_at"], name: "index_roasting_batches_on_degassed_at"
    t.index ["green_bean_lot_id"], name: "index_roasting_batches_on_green_bean_lot_id"
  end

  create_table "sessions", force: :cascade do |t|
    t.integer "user_id", null: false
    t.string "ip_address"
    t.string "user_agent"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["user_id"], name: "index_sessions_on_user_id"
  end

  create_table "users", force: :cascade do |t|
    t.string "email_address", null: false
    t.string "password_digest", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["email_address"], name: "index_users_on_email_address", unique: true
  end

  add_foreign_key "roasting_batches", "green_bean_lots"
  add_foreign_key "sessions", "users"
end
