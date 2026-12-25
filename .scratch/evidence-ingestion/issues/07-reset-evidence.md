# 07: Reset evidence safely

**What to build:** Let an operator review and clear one combination from the Evidence page without disturbing other evidence.

Blocked by: 02 Inspect accumulated evidence

Status: resolved

Branch: t3/evidence-reset-freshness
Base: feature/evidence-ingestion 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be

User stories: 25, 26, 27, 28, 29, 30

- [x] Show the control, all three definitions, archive states and all four exact totals before explicit confirmation. Support cancellation and warn that delayed contributions can arrive after reset. Explain coordinating senders for a clean boundary.
- [x] Enforce ownership, confirmation, reviewed totals and per-combination freshness atomically. Reject stale review, show changed totals and require fresh confirmation. Explain an already cleared row without changing it.
- [x] Allow archived resets. Remove only the cleared row, retain archive states and any current filters, and release deletion protection only where no associated evidence remains.
- [x] Use synthetic fixtures and independent operator sessions to test direct HTTP requests, concurrent resets, exact large values, cancellation, successful reset and remaining protection in desktop and mobile Chromium. Keep resets exclusive to browser management.

## Implementation verification

- `./setup --parallel` passed. HTTP tests first found a missing DELETE route (405), then an accepted mismatched review (302). Chromium first failed at the missing reset action. Rendering review content only while open fixed duplicate inspection text.
- Independent HTTP clients verified one winner for concurrent resets, rejection of missing or false confirmation, mismatched ownership and totals, intervening changes and recreation at identical totals. Unrelated changes remained eligible for reset.
- Desktop and mobile Chromium verified archived review, exact large totals, cancellation, changed totals, another operator clearing evidence, reload and remaining deletion protection.
- `./verify full` passed in 285,028 ms on `b2ecec2045e3f13d07d917b595f1533f0f655592` with formatting, Clippy, 53 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests. The feature tip remained at the claimed base.
- Reset uses Inertia state preservation. Combined filter testing awaits ticket 06 integration. SQLite triggers rotate freshness on insert and total updates, including ticket 01 upserts. Live ingestion races remain with ticket 08. Clean CI, reviews and integration are pending with the coordinator.

## Review correction

- Spec review passed. Standards review flagged duplicate freshness updates and ownership predicates. A migration-local macro now joins each literal SQLite trigger header to one shared SQL body at compile time. Insert and updates to the four totals retain distinct events.
- All four focused evidence tests passed before and after the refactor. The feature tip remained at the claimed base. `./verify full` passed in 281,086 ms with formatting, Clippy, 53 Rust tests, frontend checks and build, Chromium and 174 tooling tests. The coordinator handles clean CI, re-review and integration.

## Ticket 06 integration

- Merged feature/evidence-ingestion at `0d24f0fa887339073177296e197e4751a6e0d450`. The same transaction reads the control, evidence with freshness and filter options. The page and reset dialog share evidence types.
- The reset concurrency test passed with `#[laravel::test]` and two independent clients. Disabling Inertia state preservation temporarily made the new desktop Chromium check fail. With normal state preservation, desktop and mobile retained all three archived filters after clearing the last match, showed the filtered empty state and revealed the untouched row after clearing filters.
- `./verify full` passed in 228,599 ms with formatting, Clippy, 54 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests. Clean CI, reviews and integration remain with the coordinator.

## Refresh and reset ordering

- Standards passed. Spec review identified an overlapping refresh. In both desktop and mobile Chromium, releasing a held pre-reset response after the filtered empty state appeared restored the cleared row onscreen. Both sizes also failed the new check that reset is disabled while the response is held.
- Refresh and reset now share page-level busy state until Inertia finishes. Chromium checks the held response before both a changed-totals conflict and a successful filtered reset, checks refresh is blocked during reset and available afterward, and retains failed refresh recovery coverage.
- The feature tip remained at the integrated `0d24f0fa887339073177296e197e4751a6e0d450`. `TMPDIR=$HOME/.cache/haa-ci-tmp ./verify full` passed in approximately 248 seconds with formatting, Clippy, 54 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests (209.808 seconds). The coordinator handles clean CI, re-review and integration.

## Ticket 01 integration

- Merged feature/evidence-ingestion at `eee610e91a278bb4bf04bbe3f8647f2de9901f09`. The contribution handler follows the evidence page and reset handlers, ahead of private helpers. Filtered review and reset retain per-combination freshness.
- The recovery fixture removes migration 11 from history, drops the accepted contribution registry and removes migration 10 before reverting migration 09. Dropping the totals table also removes its freshness triggers and column.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, both focused Docker recovery tests passed in 307.302 seconds. `./verify full` passed in 380.30 seconds with formatting, Clippy, 62 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests. The coordinator handles clean CI and reviews.

## Standards correction

- Changed the archive refresh concurrency test to `#[laravel::test]` while preserving both independent clients and all assertions.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, all 13 definition concurrency tests passed before (0.762 s) and after (2.067 s). `./verify full` passed in 250.68 s. Clean CI and re-review remain with the coordinator.

## Ticket 04 integration

- Merged feature/evidence-ingestion at `e03b3d7b9ae27b2f91e9495961865599113f3ecc`. Archived evidence remains eligible for reset with freshness checks. Fresh contributions to archived combinations return HTTP 422 with `inactive_combination`.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 256,784 ms, including formatting, Clippy, Rust tests, frontend checks and build, desktop and mobile Chromium and 174 tooling tests. Clean CI and reviews remain with the coordinator.

## Ticket 05 integration and CodeRabbit contention finding

- Merged `feature/evidence-ingestion` at `88048cff49024a8ed9000163d884c31bb8ad11d4`. Ticket 05 fixes the inherited 500 for SQLite contention during registry lookup or acceptance.
- A writer holding the same key can still roll back. If the five-second wait expires before acceptance can be confirmed, HTTP 503 `temporarily_unavailable` with `Retry-After: 5` tells the sender to retry with the original key. Only a committed key warrants HTTP 409 `duplicate_contribution`. An earlier 409 could cause the sender to discard evidence that never committed.
- The new shared SQLite HTTP test holds the key and totals in one uncommitted transaction. Against the pre-merge handlers the retry returned 500 instead of 503. With ticket 05 it passed in 5.14 s, including the retry header, 409 after commit and all four totals counted once on the Evidence page.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 260,086 ms, including 75 Rust tests, desktop and mobile Chromium and 174 tooling tests. Clean CI, reviews and integration remain with the coordinator.

## Tickets 09 and 03 integration

- Merged `feature/evidence-ingestion` at `d09975105fec7b90c7337dcf3632d1ee3f78ba96` into `27d0470` without conflicts. The original ticket base remains unchanged. The strict submission contract and same-key contention regression both passed.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed on `37e290f9a18455685cd48a704cff48a8c1c06101` in 458,792 ms. Checks covered formatting, Clippy, 80 Rust tests (25 evidence tests in 5.59 s), frontend checks and build, desktop and mobile Chromium and 174 tooling tests in 354.477 s. The coordinator handles clean CI, reviews and integration.

## Integration

Fast-forwarded feature/evidence-ingestion to 1b0e7c3d04c9e8f0fd18b4009137643d61d800fc.
Clean CI passed full verification and Docker checks. Standards and Spec
each reported zero findings. CodeRabbit passed. Review checks passed
before and after integration.

## CodeRabbit correction for lost reset responses

- The focused desktop journey failed at the missing alert in 14.491 s. The dialog now explains that the reset outcome is unknown and advises cancellation and refresh before retrying. Dismissal or a new attempt clears the alert.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify focused browser welcome` passed in 35.881 s. Desktop and mobile Chromium aborted the reset, verified the alert, cancelled, refreshed and reopened without the alert before exercising stale review and successful filtered reset.
- `./verify full` passed in 248.25 s with formatting, Clippy, Rust tests, frontend checks and build, both Chromium sizes and 185 tooling tests in 203.107 s. The coordinator handles CI, reviews and acceptance.

## CodeRabbit correction for a committed reset with a lost response

- The new desktop case failed in 9.221 s when the request was aborted before submission. Refresh still showed the target row. The original archived case continues to cover that failure mode.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify focused browser welcome` passed in 37.195 s. Desktop and mobile Chromium forwarded the DELETE, observed the server’s 303 redirect and withheld it from the browser. After the alert, cancellation and refresh, only the reviewed combination was gone. A second operator’s stale confirmation failed after a fresh contribution restored identical totals. Reload confirmed the new evidence remained.
- With the same temporary directory, `./verify full` passed in 251.68 s, including formatting, Clippy, 85 Rust tests, frontend checks and build, both Chromium sizes and 185 tooling tests in 204.717 s. The coordinator handles clean CI, reviews and acceptance.
