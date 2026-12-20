FactoryBot.define do
  factory :brew_recipe do
    name { "Standard Espresso" }
    brew_method { "espresso" }
    water_to_coffee_ratio { 2.0 }
    water_temp_celsius { 92 }
    brew_time_sec { 28 }
    grind_size { "extra_fine" }

    trait :pourover do
      name { "Morning Pour-over" }
      brew_method { "v60_pourover" }
      water_to_coffee_ratio { 15.5 }
      water_temp_celsius { 93 }
      brew_time_sec { 180 }
      grind_size { "medium_fine" }
    end
  end
end
