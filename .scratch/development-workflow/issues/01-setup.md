# 01: Repeatable worktree initialization

**What to build:** Bring a fresh checkout to a working application with one setup command.

Blocked by: None (can start immediately)

Status: claimed

- [x] Check prerequisites, explain unsupported versions and install locked dependencies.
- [x] Create missing local configuration and a unique key, migrate SQLite, build frontend and backend and verify an HTTP response.
- [x] Rerun with existing data and prove the key, configuration and synthetic records survive. Propagate failure and stop temporary processes.
- [x] Keep incremental output private per worktree. Verify configurable six-job parallel mode and normal Cargo defaults in solo mode.

## Comments
Claimed by workflow/01 at 276791a.

Implemented Python ./setup and documented its optional --parallel [JOBS] setting.
The setup command pins build output and development SQLite to this checkout.
A separate ignored Cargo include persists the limit without editing local settings.

Red then green at the command boundary. Missing setup, ignored npm failure,
missing locked build, absent HTTP result, rejected key regeneration on rerun
and lost server exit status each failed before implementation. Six tooling
tests passed, including real Cargo job counts (6, 2 and solo), real application
startup and shutdown, different generated keys and preserved synthetic SQLite data.

Ran ./setup --parallel twice in the ticket worktree. All README checks passed.
npm reported one moderate vulnerability and two deprecated packages in locked
dependencies. No lockfile changes. Chromium, independent local CI and CodeRabbit
remain unavailable during bootstrap. Independent reviews and integration pending.
