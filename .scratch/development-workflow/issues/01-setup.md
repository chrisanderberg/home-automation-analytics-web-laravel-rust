# 01: Repeatable worktree initialization

**What to build:** Bring a fresh checkout to a working application with one setup command.

Blocked by: None (can start immediately)

Status: resolved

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
dependencies. No lockfile changes. Chromium and independent local CI
remain unavailable during bootstrap. Independent reviews and integration pending.

Review of 1116000 identified inherited Cargo output paths in the baseline
fixture (Standards) and missing Python version guidance (Spec). Reproduced
both with redirected Cargo output and a simulated Python 3.8 interpreter.
Pinned both Cargo directories in the fixture and added a Python 3.9 minimum
check before other prerequisites. Both regressions passed, then setup and all
README checks passed including seven tooling tests. CodeRabbit CLI is available.
Project gate, repeat independent review and integration pending.

Review of 8524b05 had zero Standards findings and one Spec finding.
Reproduced three jobs instead of six under CARGO_BUILD_JOBS=3. Explicit
parallel setup now ignores that inherited variable for the command.
Documented precedence for later builds. The regression passed with six
and two jobs in parallel, three inherited in solo and the measured Cargo
default in clean solo mode. Setup and all README checks passed again.

Standards and Spec reviews of 6f77bc6 returned zero findings. CodeRabbit
was incomplete because repository context was unavailable. Its executable
path finding reproduced with a native CARGO_BUILD_TARGET in the small Cargo
fixture. Setup and tooling now use Cargo's JSON compiler-artifact executable.
The fixture ran the target-specific binary and observed its expected exit.
Setup and all README checks passed. Repeat review and integration pending.

Standards and Spec reviews of bb6da07 returned zero findings. The second
CodeRabbit attempt with explicit local context remained incomplete because
the empty remote provided no repository context. Its package rename finding
reproduced after renaming the Cargo fixture. Setup and tooling now select
the binary from the root manifest by target kind. The renamed fixture ran
successfully. Setup and all README checks passed. Ticket remains claimed
pending repeat reviews and resolution of the remote context blocker.

Integrated 58f47a7aa197d7eccc67331dbb2c435df1be49db into
feature/development-workflow by fast-forward from 276791a. All four
criteria verified. README checks and the tooling suite passed. Fresh
independent Standards and Spec reviews each returned zero findings.
CodeRabbit completed with zero findings and passed at the info threshold,
clearing the earlier review blocker. The project review gate, Chromium
suite and independent local CI remain pending later bootstrap tickets.
