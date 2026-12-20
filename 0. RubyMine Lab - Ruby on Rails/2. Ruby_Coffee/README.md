# Coffee Roastery

A small Rails app for a coffee roastery. It keeps the stock of green beans,
records roasts and follows each batch until it has finished degassing, and checks
brew recipes against recommended ranges.

## Run it on your computer

You need Ruby 4.0.10.

```sh
bundle install
ruby bin/rails db:prepare
ruby bin/rails server
```

Open http://localhost:3000 and sign in with `owner@example.com` and
`coffee-roastery`. This account and the sample data are only created in
development.

Run the tests with `bundle exec rspec`. On Windows, run
`ruby bin/rails db:test:prepare` first after each new migration.

## Put it on a server

The app needs one server with Docker, a domain name, and a web server that
handles HTTPS.

1. Build the image and create a secret. Keep the secret safe and do not commit it.

   ```sh
   docker build -t coffee-roastery .
   echo "SECRET_KEY_BASE=$(openssl rand -hex 64)" > .env.production
   echo "APP_HOST=coffee.example.com" >> .env.production
   ```

2. Start the app. The volume keeps the data when the container is replaced.

   ```sh
   docker run -d --name coffee-roastery --restart unless-stopped \
     --env-file .env.production -p 127.0.0.1:3000:3000 \
     -v coffee-roastery-storage:/rails/storage coffee-roastery
   ```

3. Create your account. There is no public sign-up.

   ```sh
   docker exec -it coffee-roastery bin/rails users:set_password EMAIL=you@example.com
   ```

   The same command changes the password of an existing account.

4. Send HTTPS traffic to port 3000, for example with [Caddy](https://caddyserver.com):

   ```sh
   caddy reverse-proxy --from coffee.example.com --to localhost:3000
   ```

| Setting | Meaning |
|---|---|
| `SECRET_KEY_BASE` | Required. Signs the cookies. Changing it signs everyone out |
| `APP_HOST` | Host names the app answers to, separated by commas. Others get an error |
| `SOLID_QUEUE_IN_PUMA` | Set to `false` to run background jobs separately with `bin/jobs` |

### Backups

A copy of the database is written to `storage/backups` at 3:00 every night (Seoul
time), and the 14 newest are kept. They are on the same disk as the database, so
also copy them to another machine:

```sh
docker cp coffee-roastery:/rails/storage/backups ./backups
```

To restore one, stop the app, replace `production.sqlite3` in the volume with the
copy, and delete `production.sqlite3-wal` and `production.sqlite3-shm`.

### Limits

- The data is in SQLite, so the app runs on one server only.
- Every account can see and change everything.
- When a batch has finished degassing, the app shows it on the roast screen and
  writes it to the log. It does not send messages.

## License

Copyright 2026 yhlee. Licensed under the [Apache License 2.0](LICENSE).

Parts from other projects keep their own licenses. See
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
