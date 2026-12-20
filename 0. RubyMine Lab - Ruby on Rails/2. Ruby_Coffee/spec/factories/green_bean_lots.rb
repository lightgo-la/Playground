FactoryBot.define do
  factory :green_bean_lot do
    origin_name { "Ethiopia Washed G1" }
    remaining_weight_kg { 50.0 }
    cupping_score { 87.5 }

    trait :low_stock do
      remaining_weight_kg { 5.0 }
    end
  end
end
