# Browser verification

Run `./setup --parallel` in an agent worktree or `./setup` for a solo build.
Setup installs Playwright from the npm lockfile and its matching Chromium
headless shell inside this checkout's `node_modules`. The download requires
network access. On minimal Linux hosts, have the host administrator install
the Chromium system libraries if Playwright reports missing dependencies.

Run the controls journey alone or as part of full verification.

```sh
./verify focused browser controls
./verify full
```

Both commands build production assets. The local journey starts a loopback
server in a temporary directory with its own key, views, assets and migrated
SQLite database. It removes that directory and stops the server on success
or test failure. Each viewport has a fresh browser context and database. The local
journey starts at empty Controls, recovers an invalid draft, reopens a
saved control and exercises evidence, reports and downloads. Full verification
also runs the [analytics walkthrough](trial.md#analytics-walkthrough) on both
viewports. Repeat it with `./verify focused tooling test_analytics_trial_walkthrough` or
run `./verify docker` for the separate container replacement checks.

To check an already running **synthetic** deployment, supply its HTTP or
HTTPS origin without credentials, paths, query parameters or fragments.

```sh
./verify focused browser controls --url http://127.0.0.1:8080
```

This skips the local build and server. The caller owns the deployment and
its cleanup. The deployed journey is read-only. It checks Controls at
1280×800 and 375×812, including keyboard focus on the create button and
horizontal fit. Use only a synthetic installation.

A failure exits nonzero. The terminal shows the viewport and failed step.
Keep diagnostics local. The runner omits the URL, page contents, exception
details and server output and saves no screenshots, traces or request logs.
To exercise a deliberate keyboard failure and check cleanup, run
`./verify focused tooling test_keyboard_failure`.
