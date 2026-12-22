# 02: Isolated development servers and automatic port allocation

**What to build:** Launch two development instances without port, session or worker conflicts.

Blocked by: 01

Status: resolved

- [x] Allocate distinct application and Vite ports, display usable URLs and verify asset refresh in each instance.
- [x] Reuse available assignments after restart and recover from occupied ports and simultaneous launches.
- [x] Isolate cookies, keys, databases, logs, assets and queue workers. Stop one instance without interrupting another.
- [x] Bind to loopback by default and verify that starting development never exposes a trial.

## Comments

Claimed by workflow/02 at bac876d.

Implemented `./dev` and documented Linux usage in docs/dev.md. The launcher
builds once, runs Laravel, Vite and one queue worker per checkout and
stops them together. Separate loopback addresses isolate Laravel's fixed
XSRF cookie. Session names also differ. Setup owns the key and database.
Development pins SQLite reads and writes, suppresses child output and
reserves port numbers across checkouts. No trial or external bind option.

Red then green through the CLI and HTTP boundary. The missing launcher
failed the live asset test. The initial shared host failed concurrent
isolation, and ephemeral allocations failed restart reuse. Vite served a
synthetic private file until storage and target were denied. Inheriting a
synthetic trial write URL prevented readiness until writes were pinned.
Passing tests also exercise asset edits on both servers, CORS, an occupied
port and independent worker and server shutdown.

Setup with --parallel passed at feature base bac876d. All 12 tooling tests,
Rust formatting, strict locked Clippy, locked Rust tests, frontend type
checking, lint and formatting checks and production build passed. Chromium,
independent local CI and project review enforcement remain later bootstrap
tickets. Independent and CodeRabbit reviews pending coordinator action.

Merged feature tip 439ba33 into workflow/02 at ea0a045 without conflicts.
`./verify full` passed on the merged code, including Rust formatting,
strict locked Clippy, locked Rust tests, frontend type and style checks,
production build and all 23 tooling tests. Chromium remains unavailable
until ticket 05. Independent local CI and review enforcement remain
bootstrap work. Reviews and integration are pending.

Standards and Spec reviews of df7579f identified inherited DB_WRITE_URL
during setup. The extended isolation test failed when setup changed a
synthetic trial database. Setup now pins SQLite writes to the checkout
and clears DB_READ_HOSTS. The focused test passed with the synthetic
database byte-for-byte unchanged after setup and launch. SQLite tooling
already uses a clean migration environment. `./verify full` passed again
including all 23 tooling tests. Chromium awaits ticket 05. Fresh reviews
and integration remain pending.

Spec review of cd6e4d3 reported zero findings. Standards review flagged
duplicated database settings at low severity. Setup and dev now call the
same configure_checkout helper for SQLite isolation, local environment
and key selection. Existing tests cover this refactor. `./verify full`
passed including all 23 tooling tests. Chromium awaits ticket 05 and
fresh reviews are pending.

Standards review of 10f1632 reported zero findings. Spec review identified
an inherited APP_BASE_PATH. The regression test reproduced setup writing
into another synthetic checkout. The shared helper now sets APP_BASE_PATH
to the active checkout. The focused test confirmed the other database
remained byte-for-byte unchanged through setup and launch. No other
framework base path override surfaced in the installed 0.4.0 sources.
`./verify full` passed including all 24 tooling tests. Chromium awaits
ticket 05 and fresh reviews are pending.

Integrated 06d57dc836b230a0e040ac59b14a8cf0299ae806 into
feature/development-workflow by fast-forward from 439ba33. All four
criteria verified, including asset refresh on both instances, port reuse
and recovery, checkout isolation, independent shutdown and loopback-only
access. ./verify full passed all available checks including 24 tooling
tests. Independent Standards and Spec reviews each returned zero findings
on the integrated candidate. CodeRabbit completed with zero findings and
passed at the info threshold. Chromium, independent local CI and project
review enforcement await later bootstrap tickets.
