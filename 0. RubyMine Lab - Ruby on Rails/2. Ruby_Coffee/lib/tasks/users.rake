namespace :users do
  desc "Create a user or change their password: rails users:set_password EMAIL=you@example.com"
  task set_password: :environment do
    require "io/console"

    email = ENV["EMAIL"].presence || abort("Set EMAIL, for example EMAIL=you@example.com")
    password = ENV["PASSWORD"].presence || IO.console.getpass("Password (at least 12 characters): ")
    user = User.find_or_initialize_by(email_address: email)
    created = user.new_record?

    if user.update(password: password)
      user.sessions.destroy_all
      puts "#{created ? "Created" : "Changed the password of"} #{user.email_address}."
    else
      abort user.errors.full_messages.to_sentence
    end
  end
end
