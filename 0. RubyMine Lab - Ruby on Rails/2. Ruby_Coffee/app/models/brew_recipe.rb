class BrewRecipe < ApplicationRecord
  RULE_LABELS = {
    water_to_coffee_ratio: "ratio",
    water_temp_celsius: "temperature",
    brew_time_sec: "time"
  }.freeze
  GRIND_SIZES = %w[ extra_fine fine medium_fine medium medium_coarse coarse ].freeze

  class_attribute :brew_rules, instance_writer: false, default: {}

  def self.brew_rule(brew_method, **ranges)
    ranges.assert_valid_keys(*RULE_LABELS.keys)
    self.brew_rules = brew_rules.merge(brew_method.to_s => ranges)
  end

  brew_rule :espresso, water_to_coffee_ratio: 1.5..2.5, water_temp_celsius: 90..96, brew_time_sec: 25..30
  brew_rule :v60_pourover, water_to_coffee_ratio: 15..17, water_temp_celsius: 91..96, brew_time_sec: 150..210

  validates :name, presence: true, length: { maximum: 100 }
  validates :grind_size, inclusion: { in: GRIND_SIZES }
  validates :brew_method, inclusion: { in: brew_rules.keys }
  validate :within_recommended_ranges

  private

  def within_recommended_ranges
    brew_rules.fetch(brew_method, {}).each do |attribute, range|
      next if range.cover?(public_send(attribute))

      errors.add(attribute, "is outside the recommended #{RULE_LABELS.fetch(attribute)} (#{range})")
    end
  end
end
