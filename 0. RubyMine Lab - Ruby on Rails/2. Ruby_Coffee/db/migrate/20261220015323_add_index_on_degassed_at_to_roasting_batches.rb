class AddIndexOnDegassedAtToRoastingBatches < ActiveRecord::Migration[8.1]
  def change
    add_index :roasting_batches, :degassed_at
  end
end
