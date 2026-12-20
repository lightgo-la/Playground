FactoryBot.define do
  factory :user do
    email_address { "roaster@example.com" }
    password { "a-long-enough-password" }
  end
end
