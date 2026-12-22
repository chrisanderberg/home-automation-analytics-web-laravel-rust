# 06: Resettable synthetic operator trials

**What to build:** Give the operator a persistent, identifiable trial independent of tests and development.

Blocked by: 02, 04

Status: claimed

- [x] Start with deterministic examples and a visible synthetic indicator. Print a URL, walkthrough, expected outcomes and reset instructions.
- [x] Preserve state across restarts and unrelated tests. Reset only the selected trial and confirm the original state returns.
- [x] Default to loopback. Require explicit opt-in for protected LAN access. Retire the trial without disturbing other instances.

## Comments
Claimed by workflow/06 at 62708ab.

Implemented `./trial start|reset|retire NAME` and docs/trial.md.
Each trial keeps its own key, SQLite database and lighting model choice
in storage/app/trials/NAME. A shared Inertia prop drives the synthetic
banner. The CLI switches the example between Sunset and Fixed time.
Interactive comparison remains ticket 15. The launcher always binds
to loopback. Optional LAN use requires an operator-managed authenticated
HTTPS reverse proxy and an explicit origin on each launch.

Focused real command and HTTP tests failed first on the missing launcher,
then unsupported model selection, then unsupported protected origin.
The proxy readiness check also failed until it supplied the configured
Host header. All three tests passed, covering the guide and visible
banner, simultaneous trials, persistence across restart and disposable
SQLite migrations, reset, retirement, busy locks, an unchanged synthetic
development database and secure cookies for the proxy origin. No LAN
listener or external proxy was deployed. Authentication is the operator's
proxy responsibility.

At feature base 62708ab, ./setup --parallel and ./verify full passed,
including Rust formatting, strict locked Clippy, locked tests, frontend
types, style, production build and 27 tooling tests. Chromium awaits
ticket 05. Independent local CI and project review enforcement remain
bootstrap work. Independent reviews and integration pending coordinator.
