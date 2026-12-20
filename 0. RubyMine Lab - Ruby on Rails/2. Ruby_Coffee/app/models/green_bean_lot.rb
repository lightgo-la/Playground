class GreenBeanLot < ApplicationRecord
  MAX_WEIGHT_KG = 99_999.999

  has_many :roasting_batches, dependent: :restrict_with_error

  validates :origin_name, presence: true, length: { maximum: 100 }
  validates :remaining_weight_kg, numericality: { greater_than_or_equal_to: 0, less_than_or_equal_to: MAX_WEIGHT_KG }
  validates :cupping_score, numericality: { in: 0..100 }, allow_nil: true
end
