class RoastingForm
  include ActiveModel::Model
  include ActiveModel::Attributes

  attribute :green_bean_lot_id, :integer
  attribute :target_weight_kg # untyped: :decimal turns "abc" into 0
  attribute :roast_level, :string
  attribute :drop_temp_celsius
  attribute :development_time_ratio
  attribute :roasted_at

  validates :target_weight_kg, numericality: { greater_than: 0, less_than_or_equal_to: GreenBeanLot::MAX_WEIGHT_KG }
  validates :roast_level, inclusion: { in: RoastProfile::LEVELS.keys.map(&:to_s) }
  validates :drop_temp_celsius, numericality: { in: 0..500 }
  validates :development_time_ratio, numericality: { in: 0..100 }
  validates :roasted_at, presence: true
  validates :roasted_at, allow_nil: true, comparison: {
    greater_than: -> { 1.year.ago }, less_than: -> { 10.minutes.from_now }, message: "must be within the past year"
  }
  validate { errors.add(:green_bean_lot_id, :inclusion) unless green_bean_lot }

  # The :datetime type would read the value as UTC
  def roasted_at=(value)
    super(value.is_a?(String) ? parse_time(value) : value)
  end

  def green_bean_lot
    @green_bean_lot ||= GreenBeanLot.find_by(id: green_bean_lot_id)
  end

  def save
    return false if invalid?

    result = Roasting::ExecuteBatchService.new(
      green_bean_lot: green_bean_lot,
      target_weight_kg: target_weight_kg,
      profile: profile,
      roasted_at: roasted_at
    ).call

    errors.add(:base, result.error) unless result.success?
    result.success?
  end

  private

  def profile
    RoastProfile.new(
      level: roast_level.to_sym,
      drop_temp_celsius: drop_temp_celsius.to_d.round(1),
      development_time_ratio: development_time_ratio.to_d.round(1)
    )
  end

  def parse_time(value)
    Time.zone.parse(value)
  rescue ArgumentError
    nil
  end
end
