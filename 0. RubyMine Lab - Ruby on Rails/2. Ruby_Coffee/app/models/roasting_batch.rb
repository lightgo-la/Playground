class RoastingBatch < ApplicationRecord
  belongs_to :green_bean_lot

  enum :status, { resting: "resting", ready: "ready" }

  # The job that sets the status may run late, so these go by the clock as well.
  scope :degassed, -> { ready.or(where(degassed_at: ...Time.current)) }
  scope :degassing, -> { resting.where(degassed_at: Time.current..) }

  validates :input_weight_kg, :yield_weight_kg, numericality: { greater_than: 0 }
  validates :roast_level, inclusion: { in: RoastProfile::LEVELS.keys.map(&:to_s) }
  validates :drop_temp_celsius, :development_time_ratio, :roasted_at, :degassed_at, presence: true

  def degassed? = ready? || degassed_at.past?
end
