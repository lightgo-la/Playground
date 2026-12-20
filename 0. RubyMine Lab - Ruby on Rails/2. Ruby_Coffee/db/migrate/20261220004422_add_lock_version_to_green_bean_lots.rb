class AddLockVersionToGreenBeanLots < ActiveRecord::Migration[8.1]
  def change
    add_column :green_bean_lots, :lock_version, :integer, null: false, default: 0
  end
end
