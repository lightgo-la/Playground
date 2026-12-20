# db:prepare loads this file in production too
return unless Rails.env.development?

User.find_or_create_by!(email_address: "owner@example.com") { |user| user.password = "coffee-roastery" }

return if GreenBeanLot.exists?

ethiopia = GreenBeanLot.create!(origin_name: "Ethiopia Washed G1", remaining_weight_kg: 60, cupping_score: 87.5)
colombia = GreenBeanLot.create!(origin_name: "Colombia Supremo", remaining_weight_kg: 45, cupping_score: 85.25)
GreenBeanLot.create!(origin_name: "Guatemala SHB", remaining_weight_kg: 12, cupping_score: 84)

[
  [ ethiopia, 15, :light, 203.5, 15.5, 9.days.ago ],
  [ colombia, 12, :medium, 214, 18, 2.days.ago ],
  [ ethiopia, 10, :dark, 225, 21, 1.day.ago ]
].each do |lot, weight, level, temperature, ratio, roasted_at|
  profile = RoastProfile.new(level: level, drop_temp_celsius: temperature, development_time_ratio: ratio)
  result = Roasting::ExecuteBatchService.new(green_bean_lot: lot, target_weight_kg: weight, profile: profile, roasted_at: roasted_at).call
  raise result.error unless result.success?
end

BrewRecipe.create!(name: "House Espresso", brew_method: "espresso", water_to_coffee_ratio: 2, water_temp_celsius: 92, brew_time_sec: 28, grind_size: "extra_fine")
BrewRecipe.create!(name: "Morning Pour-over", brew_method: "v60_pourover", water_to_coffee_ratio: 15.5, water_temp_celsius: 93, brew_time_sec: 180, grind_size: "medium_fine")
