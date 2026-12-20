module Roasting
  class ExecuteBatchService
    Result = Data.define(:batch, :error) do
      def success? = error.nil?
    end

    def initialize(green_bean_lot:, target_weight_kg:, profile:, roasted_at: Time.current)
      @green_bean_lot = green_bean_lot
      @target_weight_kg = target_weight_kg.to_d.round(3)
      @profile = profile
      @roasted_at = roasted_at
    end

    def call
      return failure("Input weight must be greater than 0.") unless target_weight_kg.positive?
      return failure(drop_temp_error) unless profile.valid_drop_temp?

      # with_lock reloads the lot, so check the stock inside the block
      batch = green_bean_lot.with_lock { deduct_stock_and_create_batch if enough_stock? }
      return failure("Not enough green beans in stock.") unless batch

      NotifyDegassingReadyJob.set(wait_until: batch.degassed_at).perform_later(batch)
      Result.new(batch: batch, error: nil)
    end

    private

    attr_reader :green_bean_lot, :target_weight_kg, :profile, :roasted_at

    def enough_stock?
      green_bean_lot.remaining_weight_kg >= target_weight_kg
    end

    def deduct_stock_and_create_batch
      green_bean_lot.update!(remaining_weight_kg: green_bean_lot.remaining_weight_kg - target_weight_kg)
      green_bean_lot.roasting_batches.create!(
        input_weight_kg: target_weight_kg,
        yield_weight_kg: target_weight_kg * (1 - profile.moisture_loss_rate),
        roast_level: profile.level,
        drop_temp_celsius: profile.drop_temp_celsius,
        development_time_ratio: profile.development_time_ratio,
        roasted_at: roasted_at,
        degassed_at: roasted_at + profile.degassing_days.days
      )
    end

    def drop_temp_error
      range = profile.drop_temp_range
      "Drop temperature is out of range: #{profile.label} roast needs #{range.begin}–#{range.end}°C, got #{profile.drop_temp_celsius}°C."
    end

    def failure(message)
      Result.new(batch: nil, error: message)
    end
  end
end
