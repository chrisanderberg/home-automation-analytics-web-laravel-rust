# Home Automation Analytics

Compare automation strategies across conditions and see how the rankings
change under different definitions of success. See the [project goals](PROJECT.md),
[domain glossary](GLOSSARY.md) and [port guide](docs/port.md).

This repository starts from [Laravel for Rust at 8b885b9](https://github.com/laravel/rust/tree/8b885b91778d23800fe3cc73508d0e48315ad3b5).
The starter still displays the Laravel welcome page.

## Local development

Use Python 3.9+, Rust and Cargo 1.99+ and Node.js 24 with npm.
Run `./setup` from a fresh checkout or after dependencies change. It installs
locked dependencies, builds the app, initializes the local key when missing,
migrates the worktree's SQLite database and checks the home page on a temporary
loopback port. Reruns preserve your configuration and records. Stop development
servers in this checkout before reinstalling dependencies.

For concurrent worktrees, use `./setup --parallel` in each to limit Cargo to
six jobs or `./setup --parallel 3` to set another limit. The setting persists
in the ignored `.cargo/setup.toml` until a solo `./setup` restores Cargo defaults.
Explicit `--parallel` overrides `CARGO_BUILD_JOBS` during setup. Solo setup
and later direct Cargo commands honor that environment variable ahead of the
worktree setting. Unset it to use the saved limit.
Keep Cargo's target and build directories local when running commands directly.

Run `cargo run --locked` and open http://127.0.0.1:8000. For live frontend
and backend development, use `npm run dev` instead.

The app stores development data in `storage/app/database.sqlite`. Keep this
file and the generated `.env` private. HTTP tests use in-memory SQLite.

## Verification

After setup, use `./verify` from the checkout. The tooling suite uses the
built application and assets.

```sh
./verify focused rust welcome
./verify focused tooling test_fast_rust
./verify fast rust
./verify fast frontend
./verify fast tooling
./verify fast
./verify full
```

Focused runs filter test names and fail if no tests match. Fast Rust checks
formatting, strict Clippy and Rust tests. Fast frontend runs TypeScript and
Vite Plus checks. Omit the suite to run all fast checks including tooling.
Full verification also builds production assets and reports the missing
Chromium suite until ticket 05 adds browser tests. Verification stops at the
first failed check and names it for reruns.

## Private installation with Docker Compose

Use a dedicated checkout, Docker Engine 28+, Compose v2.20.2+ and OpenSSL.
Run these commands from the repository root. No native development setup
is needed. Choose a stable Compose project name for this installation and
keep using it so Compose finds the same volume.

Generate the production key once. The subshell refuses to overwrite an
existing file. Keep a secure copy separate from database backups. Anyone
with Docker access can inspect the environment, so keep container details
and rendered Compose configuration private.

```sh
(umask 077 && set -C && key=$(openssl rand -base64 32) &&
    printf 'HAA_APP_KEY=base64:%s\n' "$key" > .env.production)
```

After successful key generation, launch the application. Unset any exported
override so the file supplies the key.

```sh
unset HAA_APP_KEY
docker compose -p haa --env-file .env.production up --build --wait
docker compose -p haa --env-file .env.production ps
```

Open http://127.0.0.1:8000 on the Docker host. Compose builds the locked
frontend and Rust server locally. Only the native server, views and static
files ship in the runtime image. The container runs as UID and GID 10001,
migrates before listening and exits on failure. The health check probes
`/up`. Debug pages, application request logging and OpenTelemetry are disabled.
Keep proxy access logging disabled too.

Run exactly one instance per volume. The named `haa_data` volume stores
`/app/storage/app/database.sqlite`. To stop, use
`docker compose -p haa --env-file .env.production down`. Never add `-v`
or prune this volume. Retain the same key and take a verified backup
before upgrading. Forward migrations can change the database permanently.

The application has no operator login. Keep the loopback binding and use
an authenticated SSH tunnel for remote access, for example
`ssh -N -L 127.0.0.1:8000:127.0.0.1:8000 operator@private-host`, then
open the same loopback URL on the client. Keep access limited to trusted
operators. Any future external ingestion needs its own installation
credential, separate from the application key.

Developers with Compose installed can run `python3 -B tests/deployment.py`
after `./setup` to exercise the resolved configuration, migration failure,
health and privacy against a native build with disposable SQLite storage.
These checks do not require daemon access or touch the installation.

<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Contributing

We welcome bug reports and feature ideas as [issues](https://github.com/laravel/rust/issues). This repository doesn't accept pull requests from outside contributors. Instead, once the Laravel team approves an issue, an agent makes the change and opens the pull request. To learn what makes a good issue and what happens after you open one, check out the [contribution guide](https://github.com/laravel/rust/blob/8b885b91778d23800fe3cc73508d0e48315ad3b5/CONTRIBUTING.md).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
