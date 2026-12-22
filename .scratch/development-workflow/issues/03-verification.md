# 03: Focused, fast and full verification commands

**What to build:** Let developers select a narrow test or verify an entire candidate with clear failure reports.

Blocked by: 01

Status: resolved

- [x] Demonstrate red and green focused runs and fast checks for affected Rust and frontend code.
- [x] Run formatting, strict Clippy, Rust tests, type checking, frontend checks and production build in full mode. Include browser and tooling suites as they land.
- [x] Inject a failing check and verify nonzero exit and an actionable summary. Report unavailable checks during bootstrap.

## Comments

- Claimed on workflow/03 at bac876d. Exercise ./verify exit status, output and executed suites at the CLI boundary with synthetic tools, then verify real tool compatibility locally.

Implemented focused Rust and tooling filters, fast suite selection and full
verification. Pinned Cargo outputs to the worktree and documented the CLI.

Red then green at the CLI boundary. The first focused test failed with no
executable. Later tests caught false success on an empty Rust selection,
missing suite options, and shared Cargo output paths. Injected npm check
exit 42 produced a nonzero result naming the failed command and exit status.

On bac876d with ticket changes, ./setup --parallel succeeded. A real missing
Rust filter failed and focused welcome and test_fast_rust passed. Fast Rust
and frontend passed. ./verify full passed formatting, strict Clippy, both
Rust tests, type checking, frontend checks, production build and 15 tooling
tests. Chromium is explicitly unavailable pending 05. Independent local CI
and CodeRabbit enforcement are pending bootstrap. Reviews and integration
remain with the coordinator.

Integrated b2cb2d1cc8407825a33ca80be7dfbf23274ea5e8 into
feature/development-workflow by fast-forward from bac876d. All three
criteria verified, including focused and fast runs, full verification
with 15 tooling tests, and failure reporting. Independent Standards and
Spec reviews each returned zero findings. CodeRabbit completed with zero
findings and passed at the info threshold. Chromium, independent local CI
and project review enforcement remain pending later bootstrap tickets.
