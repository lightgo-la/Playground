require "rails_helper"

RSpec.describe DatabaseBackupJob do
  self.use_transactional_tests = false # VACUUM fails inside a transaction

  after { GreenBeanLot.delete_all }

  it "copies the data and keeps only the newest copies" do
    create(:green_bean_lot, origin_name: "Backed Up Lot")

    Dir.mktmpdir do |directory|
      old_copies = (1..DatabaseBackupJob::KEEP).map { |day| format("202601%02d-030000.sqlite3", day) }
      FileUtils.touch(old_copies.map { |name| File.join(directory, name) })
      FileUtils.touch(File.join(directory, "keep-me.sqlite3"))

      described_class.perform_now(directory: directory)

      copies = Dir.children(directory).sort
      newest = copies[-2]
      expect(copies).to eq(old_copies.drop(1) + [ newest, "keep-me.sqlite3" ])

      database = SQLite3::Database.new(File.join(directory, newest), readonly: true)
      expect(database.execute("SELECT origin_name FROM green_bean_lots").flatten).to eq([ "Backed Up Lot" ])
      database.close
    end
  end
end
