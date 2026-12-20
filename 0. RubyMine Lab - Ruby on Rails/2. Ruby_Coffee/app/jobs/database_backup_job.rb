class DatabaseBackupJob < ApplicationJob
  KEEP = 14

  def perform(directory: Rails.root.join("storage/backups").to_s)
    FileUtils.mkdir_p(directory)
    path = File.join(directory, "#{Time.current.strftime("%Y%m%d-%H%M%S")}.sqlite3")
    copy_database("#{path}.tmp")
    File.rename("#{path}.tmp", path)

    old = Dir.children(directory).grep(/\A\d{8}-\d{6}\.sqlite3\z/).sort[...-KEEP]
    old.each { |name| File.delete(File.join(directory, name)) }
  end

  private

  def copy_database(path)
    FileUtils.rm_f(path)
    ApplicationRecord.with_connection { |db| db.execute("VACUUM INTO #{db.quote(path)}") }
  end
end
