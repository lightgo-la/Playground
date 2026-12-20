Rails.application.routes.draw do
  get "up" => "rails/health#show", as: :rails_health_check

  root "green_bean_lots#index"

  resource :session, only: %i[ new create destroy ]
  resources :green_bean_lots, except: :show
  resources :roasting_batches, only: %i[ index new create ]
  resources :brew_recipes, except: :show
end
