# Home Automation Analytics

Compare automation strategies across conditions and see how the rankings
change under different definitions of success. See the [project goals](PROJECT.md),
[domain glossary](GLOSSARY.md) and [port guide](docs/port.md).

This repository starts from [Laravel for Rust at 8b885b9](https://github.com/laravel/rust/tree/8b885b91778d23800fe3cc73508d0e48315ad3b5).
Try the [analytics walkthrough](docs/trial.md#analytics-walkthrough) to see how widening
the acceptable timing window changes the ranking. The trial calculates scores from isolated synthetic evidence.

## Shared controls

Open the home page and choose **Create your first control**. Each control
starts with the All condition and Default evaluation variant. It stays
Incomplete until it has a model. Open a control to move between Experiment,
Evidence, Rankings and Compare. The last three offer a full control CSV.

Use this installation only on a trusted home network. Browser management
has no sign-in. Anyone with access can view and manage the same collection.
API credentials do not restrict browser access. Limit access at the network
or proxy and disable request logging. Keep credentials, personal observations
and sensitive household details out of names and descriptions.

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

Run `./dev` in each worktree and open the first URL it prints. The launcher
isolates browser sessions and starts the web server, queue worker and Vite
on loopback. See [local development](docs/dev.md) for restart and proxy
instructions.

The app stores development data in `storage/app/database.sqlite`. Keep this
file and the generated `.env` private. HTTP tests use in-memory SQLite.

## Verification

After setup, use `./verify` from the checkout. The tooling suite uses the
built application and assets. The SQLite contention test runs application
migrations, then uses two Python connections to verify that rollback
releases a write lock. Application retry policy is outside this test.

```sh
./verify focused rust fresh_installation
./verify focused tooling test_fast_rust
./verify fast rust
./verify fast frontend
./verify fast tooling
./verify fast
./verify full
./verify docker
```

Focused runs filter test names and fail if no tests match. Fast Rust checks
formatting, strict Clippy and Rust tests. Fast frontend runs TypeScript and
Vite Plus checks. Omit the suite to run all fast checks including tooling.
Full verification also builds production assets and runs the [Chromium journey](docs/browser.md).
Verification stops at the first failed check and names it for reruns.

Run `./verify docker` for deployment changes and every main candidate. It
requires Docker Engine 28+ on a local Unix socket and Compose v2.24.4+.
The check rebuilds without cached layers and runs Chromium on a loopback
port assigned by Docker. It checks migrations, production settings,
health, logs and error diagnostics, replaces the container, then restores
a synthetic SQLite record into a fresh volume. It also runs the deployment
and recovery suites below. Generated keys, backups and Compose resources
are disposable. Allow several minutes for the clean release build.

## Experiment discovery (v1)

Follow the [sender integration guide](docs/sender.md) to discover identifiers,
submit evidence and retry safely with curl.

The [OpenAPI 3.1 contract](docs/openapi.json) includes synthetic request,
response and error examples. Breaking changes require a new major version
in the URL. Rust replaces Go’s unversioned `POST /api/discovery/controls`
and `POST /api/discovery/definitions` with the v1 lookup routes below and
adds control listing and whole-experiment lookup. Discover identifiers on
each installation before storing them.

Run `./verify focused rust openapi` to compare the examples and actual HTTP
exchanges with the schemas. Local and hosted `./verify full` include these
tests. They use an isolated database and synthetic credentials and run
independently of Go.

Browser management remains open to everyone with network access even when
discovery is disabled. Restrict access to a trusted network. Keep bearer
credentials private and use a protected connection such as a TLS proxy
with access logging disabled for remote clients.

Discovery and ingestion share one installation-wide `ANALYTICS_API_TOKEN`. With no token
or fewer than 32 characters, both return 503 and startup continues.
For first-time setup after creating the private `.env.production` below,
append a random token without printing it.

```sh
(test -f .env.production && ! grep -q '^ANALYTICS_API_TOKEN=' .env.production &&
    token=$(openssl rand -hex 32) && printf 'ANALYTICS_API_TOKEN=%s\n' "$token" >> .env.production)
```

Send exactly one `Authorization: Bearer <token>` header. Missing, invalid or
multiple credentials receive 401 with a Bearer challenge. Keep the token out
of URLs, browser code, shell history, logs and version control. To rotate,
replace the value in the private environment file with fresh random hex
from a password manager or OpenSSL, then recreate the app to reload it.

```sh
unset ANALYTICS_API_TOKEN HAA_APP_KEY
docker compose -p haa --env-file .env.production up -d --force-recreate --wait app
```

The previous token stops working. The volume and identifiers stay intact.
For native installations set the same variable in the server environment
and restart the process after changes.

- `GET /api/v1/controls` returns an array of all controls, including archived
  controls. Each object contains only `id`, `name` and the boolean `archived`.
- `POST /api/v1/controls/lookup` is read-only. Send `application/json` with
  a single string field, e.g. `{"name":"Porch"}`. Matching uses the same
  Unicode whitespace and case rules as management. The response is the
  current holder's object, including when archived. Invalid input returns
  400 and an unknown name returns 404.
- `POST /api/v1/definitions/lookup` takes `control_id` (a hyphenated UUID
  from control discovery), `kind` (`model`, `condition` or `evaluation_variant`)
  and `name`. It returns the definition's `id`, `name` and `archived`, plus
  `control_archived` for the parent. A suspended control can still have active
  definitions. A missing control or no match within that control and kind
  returns 404 with `{"error":"definition_not_found"}`.
- `POST /api/v1/experiments/lookup` takes the same body as control lookup.
  It returns a `control` object and three arrays named `models`, `conditions`
  and `variants`. Each object contains only `id`, `name` and its own `archived`
  flag. Empty arrays and archived entries are included. Both control and
  experiment lookup return 404 with `{"error":"control_not_found"}` for
  unknown control names.
- `/api/version` remains separate and reports the framework version.

All lookups are read-only. Put names in the JSON body and keep them out of
URLs. Supply exactly the listed fields once each as strings. Names must
contain 1–100 characters after trimming and collapsing Unicode whitespace.
All lookups resolve reused names to the current holder. Unlike Go's discovery
routes, v1 returns 400 with `{"error":"invalid_lookup"}` for malformed IDs
or unsupported kinds, as it does for other invalid lookup bodies.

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
unset HAA_APP_KEY ANALYTICS_API_TOKEN
docker compose -p haa --env-file .env.production up --build --wait
docker compose -p haa --env-file .env.production ps
```

Open http://127.0.0.1:8000 on the Docker host. Compose builds the locked
frontend and Rust server locally. The runtime image includes the native
server, `resources/views/app.html` and static files. Keep the build inputs
in `.dockerignore` and the runtime copies in `Dockerfile` current when
adding assets or templates. The container runs as UID and GID 10001,
migrates before listening and exits on failure. The health check probes
`/up`. Debug pages, application request logging and OpenTelemetry are disabled.
Keep proxy access logging disabled too.

Compose uses `unless-stopped`. Docker restarts the app after a crash
or daemon restart unless you stopped it manually. Failed key checks or
migrations exit before serving and Docker retries startup. To halt retries,
unset `HAA_APP_KEY` and run
`docker compose -p haa --env-file .env.production stop`.
Resolve the failure before running
`docker compose -p haa --env-file .env.production up --wait`.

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

See [Evidence storage](docs/evidence-storage.md) to estimate database and
backup space from reporting frequency and combination count.

### Back up before upgrading

Use Python 3 and the same local Docker daemon and Compose project name
(`haa` here). Both `./backup` and `./restore` require a local Unix socket.
Each command uses the socket it resolved at startup for both volume
inspection and maintenance, even if the active Docker context changes.
Check the selected context before each command.

Pause all evidence senders before backup or recovery. Let in-flight requests
finish and keep pending contributions with their original keys. Stop traffic
and all writers, including any manual SQLite tools. The entrypoint and
maintenance commands lock the volume exclusively.
Keep the current release and store a separate protected copy of
`.env.production` off the host. The archive excludes the application key.
Without that same key, encrypted state can become unreadable.

Run each step only after the previous one succeeds.

```sh
docker compose -p haa --env-file .env.production stop
mkdir -p "$HOME/haa-backups"
./backup haa "$HOME/haa-backups/before-upgrade.zip"
```

Choose a new filename each time. A disposable, network-disabled
`python:3.13-slim-bookworm` container uses SQLite's backup API and checks
database integrity. Backup and restore require a nonempty prefix of this
release's migrations and the corresponding baseline tables. A rollback
copy can preserve later migrations after a failed upgrade. Restore that
copy with the matching newer release. The host verifies the ZIP checksum before publishing
a private file. Allow space for several database copies. The ZIP contains
the whole database including sessions and is unencrypted. Protect it like
the live volume, keep an encrypted off-host copy and keep it out of Git.
Only restore trusted archives from this installation.

Switch to the new release, then run the launch command above and verify
health and expected data before reopening traffic. If an upgrade fails,
stop the application, switch back to the saved release and restore the
pre-upgrade archive. Restoring discards changes made after that snapshot.

### Recover a stopped installation

For a new Docker host, restore the original key file with private permissions
and create the volume before starting the application.

```sh
unset HAA_APP_KEY ANALYTICS_API_TOKEN
docker compose -p haa --env-file .env.production create --build app
./restore haa "$HOME/haa-backups/before-upgrade.zip"
```

For an existing database, check the project name and archive, then confirm
replacement explicitly after stopping the app.

```sh
docker compose -p haa --env-file .env.production stop
./restore haa "$HOME/haa-backups/before-upgrade.zip" --replace
```

Restore checks the archive, migration table and SQLite integrity before
atomic replacement. It prints the path of a verified snapshot of the
previous database retained on the volume. To recover that copy, substitute
its printed filename in
`docker compose -p haa --env-file .env.production cp app:/app/storage/app/previous-EXAMPLE.zip "$HOME/haa-backups/"`
and use that archive with the stopped restore procedure. If the existing
database cannot be backed up or SQLite sidecars remain, preserve the entire
volume and recover into a fresh project using a new name consistently.
After successful recovery run the launch command, check health and verify
the expected data before resuming writes.

One snapshot restores evidence totals and accepted
contribution keys together. An older snapshot loses all later changes,
including the record of contributions acknowledged after the backup.
Their keys are absent, so a retry can add those measurements again.
Contributions discarded by senders after acknowledgment may be unrecoverable.

Before restarting senders, agree on the restored snapshot and which pending
or retained contributions to retry. Use each contribution’s original key.
A duplicate response confirms that the snapshot or a subsequent retry
already recorded that key. Resume normal submissions after reconciliation.

Developers can run `python3 -B tests/recovery.py` with Docker daemon access
to exercise disposable Compose volumes and synthetic records.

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

## Independent local CI

Commit the candidate and incorporate the current local destination branch.
Run these commands from the candidate checkout before integration.

```sh
./ci run --scope ticket --target feature/development-workflow
./ci check --scope ticket --target feature/development-workflow
```

Use `--scope feature --target main` for an assembled feature or
`--scope standalone --target main` for an independent main candidate.
CI uses the installed toolchain and downloads dependencies again. It runs
`./setup --parallel` and `./verify full` at committed HEAD in a disposable
clone with its own home, storage and dependency caches. CI skips temporary
directories inside the source worktree or under Cargo configuration,
trying `/tmp` and `/var/tmp` as fallbacks. Local edits are
excluded. Commit changes to `ci` itself before running it. Use a trusted
local checkout and system tools. The clone provides isolation for tests,
not a sandbox for untrusted code.

CI sets `CI=true` for setup and verification, even if your shell sets a
different value. Read stderr for elapsed seconds per attempted stage,
including failed stages. For example, `CI full: 82.315s` measures only
`./verify full`. Clone time is excluded. Timings stay out of the receipt.

Every main candidate also runs `./verify docker`. For tickets this applies
to changes to Docker build inputs, Compose, recovery or deployment tests.
Keep `DEPLOYMENT` in `ci` current when adding build inputs. Specify
`DOCKER_CONFIG` when using a named context outside the temporary home.

CI skips external review. The run invalidates the matching receipt before
setup. Only success writes a replacement under the common Git directory
in `haa-ci`. The check command validates that receipt against HEAD, scope,
target branch and tip, and required checks. It reports pending while a
matching run is active. Retry once the run finishes, before fast-forwarding.
Review and integration separately require a clean working tree.

## Integrate locally

For disposable linked agent checkouts only, the coordinator runs
`./integrate --register-agent` in the source after setup. Registration
attests the checkout and its generated artifacts are disposable, including
`target/`, `node_modules/`, `public/build/`, local setup files and synthetic
development storage. The local Git marker stores a digest of the registered
synthetic database. A migration rerun that leaves identical contents on the
same inode permits retirement. Changed contents or a replacement preserve
the checkout. Keep personal files outside these directories.
Never register an operator checkout. Registration follows neither a change
of branch nor a move to another path.

After a verified ticket fast-forward, `./integrate` automatically removes
an eligible registered source with Git. It keeps the branch and shared
receipts. It reports skipped cleanup for uncertain ownership, changed local
setup, unexpected ignored files, unfinished work, active servers or retained
trials. Stop owned servers through their launcher before integrating.
Setup, verification, CI, development and trial commands share a lock on
their checkout directory. Retirement needs exclusive access and skips
without waiting if a command holds the lock. Cleanup sends no signals. Keep main candidates through the authorized push.

From the clean candidate worktree, use the same scope and original base
as `./review start`. Set `SHA` to the full reviewed commit and `DEST` to
the root of the linked worktree with the target branch checked out.

```sh
./integrate --candidate "$SHA" --destination "$DEST" \
    --base "$BASE" --target feature/development-workflow --scope ticket \
    --spec .scratch/development-workflow/spec.md \
    --ticket .scratch/development-workflow/issues/12-integration.md
```

The clone-wide lock serializes integrations and receipt invalidation.
Leave both checkouts alone while it runs. Manual Git commands bypass
the lock. If the target advances, incorporate it on the candidate branch,
resolve conflicts, repeat verification, independent CI and fresh reviews
from the original base, then retry with the new SHA.

For main, repeat the checks under `--target main --scope feature` without
a ticket or use `--target main --scope standalone` with its ticket. Obtain
operator acceptance of user-facing changes and separate authorization
for that exact main merge. Only then add `--authorize-main "$SHA"` to
attest to authorization. The command fast-forwards locally and rechecks
review evidence in the destination. If that last check fails, inspect
the updated branch and stop before publication. Keep the source worktree
through the authorized push.

## Publish and monitor main

After operator acceptance where applicable and explicit authorization for
this main merge, complete the local review, CI and integration gates. Keep
intermediate branches local. From the clean main checkout, confirm that
`origin` points to the intended repository and record the authorized SHA
before pushing. Stop on any mismatch or failed command.

```sh
published=$(git rev-parse refs/heads/main)
echo "$published"
```

Compare the full SHA with the authorized revision. Push only that revision
and check that the remote main tip matches it. Never force a rejected push.

```sh
test "$(git rev-parse refs/heads/main)" = "$published" &&
    git push origin "${published}:refs/heads/main" &&
    git ls-remote --exit-code origin refs/heads/main
```

CI runs setup and full verification on fresh runners with synthetic data.
Every main push and pull request also runs Docker verification. Automatic
hosted CodeRabbit reviews are disabled. Reviews stay local. Using
GitHub CLI authenticated for Actions read access, query the repository
that received the push. Set `repo` to its owner and name.

```sh
repo=OWNER/REPOSITORY
gh run list --repo "$repo" --workflow ci.yml --branch main --event push \
    --commit "$published" --json headSha,headBranch,event,workflowName,status,conclusion,url |
    ./hosted-report "$published"
```

Repeat the query every 30 seconds while waiting for the run to appear
and finish. Exit 2 means unconfirmed. Investigate persistent absence,
ambiguous results, mismatches or CLI errors before claiming verification.
Exit 0 confirms success. Exit 1 reports an unsuccessful conclusion.
Record the SHA, run URL and conclusion locally. On failure, promptly
report these and the failed step to the operator. Inspect the run privately
and reproduce the step locally against that revision with synthetic data.
Keep logs and credentials out of reports. Leave main unchanged during
investigation. Any corrective merge needs fresh verification and approval.
Deployment requires separate authorization.
