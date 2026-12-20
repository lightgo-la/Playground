FactoryBot.define do
  factory :roasting_batch do
    green_bean_lot
    input_weight_kg { 15.0 }
    yield_weight_kg { 13.05 }
    roast_level { "light" }
    drop_temp_celsius { 200.0 }
    development_time_ratio { 15.5 }
    roasted_at { Time.current }
    degassed_at { 7.days.from_now }
    status { :resting }
  end
end
