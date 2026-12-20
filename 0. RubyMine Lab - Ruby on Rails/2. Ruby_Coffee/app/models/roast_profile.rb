# Plain Ruby, so its spec runs without loading Rails.
class RoastProfile < Data.define(:level, :drop_temp_celsius, :development_time_ratio)
  Level = Data.define(:label, :drop_temp_range, :moisture_loss_rate, :degassing_days)

  LEVELS = {
    light: Level.new(label: "Light", drop_temp_range: 196..210, moisture_loss_rate: 0.13, degassing_days: 7),
    medium: Level.new(label: "Medium", drop_temp_range: 210..220, moisture_loss_rate: 0.16, degassing_days: 5),
    dark: Level.new(label: "Dark", drop_temp_range: 220..232, moisture_loss_rate: 0.19, degassing_days: 3)
  }.freeze

  def initialize(level:, drop_temp_celsius:, development_time_ratio:)
    raise ArgumentError, "Unknown roast level: #{level.inspect}" unless LEVELS.key?(level)
    unless (0..100).cover?(development_time_ratio)
      raise ArgumentError, "DTR must be between 0 and 100: #{development_time_ratio.inspect}"
    end

    super
  end

  def label = standard.label
  def drop_temp_range = standard.drop_temp_range
  def moisture_loss_rate = standard.moisture_loss_rate
  def degassing_days = standard.degassing_days

  def valid_drop_temp?
    drop_temp_range.cover?(drop_temp_celsius)
  end

  private

  def standard = LEVELS.fetch(level)
end
