module Roasting
  class NotifyDegassingReadyJob < ApplicationJob
    discard_on ActiveJob::DeserializationError

    def perform(batch)
      return unless batch.resting?

      batch.ready!
      logger.info "Degassing finished: batch ##{batch.id} (#{batch.green_bean_lot.origin_name}, #{batch.yield_weight_kg.to_f} kg)"
    end
  end
end
