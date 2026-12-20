module RoastingBatchesHelper
  def scale_range
    ranges = RoastProfile::LEVELS.values.map(&:drop_temp_range)
    ranges.first.begin..ranges.last.end
  end

  def roast_label(batch)
    tag.span(RoastProfile::LEVELS.fetch(batch.roast_level.to_sym).label, class: "roast roast-#{batch.roast_level}")
  end

  def degassing_percent(batch)
    elapsed = Time.current - batch.roasted_at
    (elapsed / (batch.degassed_at - batch.roasted_at) * 100).clamp(0, 100).round
  end

  def lot_options(lots, selected)
    options = lots.map do |lot|
      [ "#{lot.origin_name} (#{kg(lot.remaining_weight_kg)})", lot.id, { data: { stock: lot.remaining_weight_kg } } ]
    end
    options_for_select(options, selected)
  end
end
