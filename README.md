# Zero to Production in Rust + React

This is an implementation of the Actix-web newsletter app based on Luca Palmieri's book of the same name. A single page application React frontend is added as a user interface. It's a hands-on experience in professional Rust web stack and modern typescript frontend tooling.

The book version used as reference is 2021. Some of the libraries had subtle changes in their APIs, feature flags and types in current versions. For example instead of `once_cell` crate for the Lazy initialization in integration tests, I used `LazyLock` from `std::sync`, as it is stabilized now.
Some of the libraries used in the book are used with original downgraded versions for compatibility and interoperability. As a result, this codebase might not have the latest security advisory patches applied and shouldn't be used or derived from in production (despite the name).
If you need a scaffolding to base something on, the original project github repo [Zero to Production in Rust](https://github.com/LukeMathWalker/zero-to-production) will always be a safer bet.

## Differences with the original project
* Added a UI in `frontend` directory built with React, Rsbuild, Tanstack Query for React, React Router and Tailwindcss.
* Added docker compose setup for easier ops and communication between app docker and database docker in local development environment. So it is easy to test the app in both development and production mode in local.
* CSRF protection is handled with a custom HMAC middleware
* Idempotency key checks, response storage and early returns with stored responses are handled with a custom idempotency middleware
* Mailtrap API for email testing instead of Postmark. The free tier supports only text based emails.
* Email testing is done based on direct response from Mailtrap server instead of a mock server.
Successful mailtrap API send requests return a list of `message_id`s and this `message_id` is used to further query Mailtrap API for text contents of the email in test inbox (sandbox). I think this is a better and more realistic way to test email based user stories.
* Since frontend is SPA, mutation requests are JSON based instead of url-encoded forms
* The `modname/mod.rs` directory structure is not used. The more preferred approach `modname.rs` in root and submodules in `modname` directory is used.
* DigitalOcean deployment setup is omitted
* SSL support is disabled

# Running
Before running the app, make a copy of `.env-example` file as `.env` and fill in the credentials
with your local credentials. Some of the items in the file are Mailtrap specific and based on their API.
There's also another `.env-example` for the frontend in `frontend` directory that will need the same.
* You'll need `psql` on your system and `sqlx-cli` on your Rust installation.
* You'll need `Node.js` and `pnpm` installed for the frontend build.
* Run `pnpm install` in `frontend` directory to pull frontend dependencies.
* The build script `build.rs` will automatically build the frontend with a `cargo run`, putting release artifacts in `frontend/dist`.
* The admin account created in migration has `admin` as username and `adminpassword` as password.

## Running on the local machine (development mode)
* Run `./scripts/init_db.sh`. Starts the db docker container. This will also migrate the database
* Run `./scripts/init_redis.sh`. This will start a Redis container to hold session data
* Run `cargo run`
* In `frontend` directory run `pnpm run dev` to launch frontend development server or visit `http://localhost:8000` for production frontend build

## Running containerized in Docker (production mode)
* Run `docker compose up`
* Run `sqlx migrate run`
* Navigate to `http://localhost:8000` to view the production build of the frontend

# Testing
* Running all tests at once with `cargo test` command might result in 429 too many requests (or idempotency failure) from the Mailtrap server.
It is better to run email bearing tests in groups with commands like `cargo test newsletter` or `cargo test subscriptions` instead.
Or better still run the full test suite with a single thread: `cargo test -- --test-threads=1`
* Some tests have delays at the beginning to keep Mailtrap's API from returning 429 too many requests.
The delay is set conservatively as 5 seconds. Tests might take some extra time because of that, but better safe than sorry.

# Screenshots
![Zero2Prod Main Screen](https://github.com/burumdev/rust_zero_to_production_react/blob/main/screenshots/zero2prodmain.jpg "Zero2Prod Main Screen")
![Zero2Prod Admin Login](https://github.com/burumdev/rust_zero_to_production_react/blob/main/screenshots/zero2prodlogin.jpg "Zero2Prod Admin Login")
![Zero2Prod Newsletter Admin](https://github.com/burumdev/rust_zero_to_production_react/blob/main/screenshots/zero2prodnewsletters.jpg "Zero2Prod Newsletters Admin")
