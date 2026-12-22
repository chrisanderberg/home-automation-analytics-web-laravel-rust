# 04: SQLite isolation and concurrency testing

**What to build:** Exercise realistic persistence and contention without touching development data.

Blocked by: 01

Status: claimed

- [x] Retain isolated in-memory HTTP tests and provide disposable file-backed databases for independent connections.
- [x] Test migrations, rollback, competing writers and reopen after restart using deterministic synthetic records.
- [x] Verify parallel cleanup on success and failure and compare development state before and after.

## Comments
Claimed by workflow/04 at bac876d.

Kept the Rust HTTP suite on its existing in-memory configuration. Shared
the setup suite's Cargo artifact discovery with the new tooling tests.
The compiled app migrates a temporary SQLite file in an isolated working
directory. Independent Python SQLite connections exercise the migrated
users table with deterministic synthetic records. A second migration
process reopens committed data after all connections close.

Focused unittest runs failed first on missing migration and connection
helpers, then on the missing workspace argument for cleanup. All three
passed after implementation. The competing writer sees no uncommitted row,
fails immediately to acquire the lock and succeeds after rollback. Two
parallel fixtures commit the same unique email independently. Both clean
up, including after an injected exception, leaving the synthetic development
database unchanged.

At base bac876d, ./setup --parallel and all README checks passed, including
10 tooling tests, formatting, strict Clippy, Rust tests, frontend types,
lint and production build. The worktree development SQLite file digest
and file list matched before and after verification. Chromium, independent
local CI and project review automation await later bootstrap tickets.
Independent reviews and integration pending with the coordinator.
