# 05: Guarantee safe concurrent submissions and retries

**What to build:** Let independent senders contribute concurrently and recover from uncertain responses without losing or double-counting measurements.

Blocked by: 01 Accept an authenticated evidence contribution

Status: resolved

Branch: t3/evidence-idempotency-races

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 11, 12, 14, 15, 16, 17

- [x] Simultaneous submissions of one key add at most once across combinations. Concurrent distinct keys accumulate exactly once each without overwriting totals.
- [x] Allow up to five seconds for SQLite write access. On persistent contention return 503 temporarily_unavailable with Retry-After, distinct from disabled configuration. Return a sanitized 500 for unexpected internal failure.
- [x] Prove through shared-database HTTP tests that a failed first attempt leaves all totals unchanged and the key reusable. Retry a lost response with the same key and verify duplicate confirmation and unchanged totals.
- [x] Exercise contention recovery and verify precise totals through public behavior using synthetic clients.

## Implementation and verification

Laravel for Rust 0.4.0 already reserves the SQLite writer at transaction start and defaults to a five-second busy timeout. The new contention test initially received 500 after that wait. Both registry lookup and acceptance now translate SQLite Busy and Locked errors to 503 temporarily_unavailable with a five-second Retry-After. Other failures retain the sanitized 500 internal_error.

Independent clients sharing a migrated disposable SQLite file verified concurrent accumulation, one winner across competing conditions, and duplicate confirmation after discarding the first response. A blocked writer and an injected registry failure each preserved all four inspected totals and allowed the original key to succeed after recovery. Existing transaction behavior passed those race and rollback checks without changes.

Setup passed with `./setup --parallel`. All 12 tests in `cargo test --test evidence` passed in 5.22 s. The feature tip remained at the recorded base. `./verify full` passed in 290.459 s including formatting, Clippy, 65 Rust tests, frontend checks and build, Chromium and 174 tooling tests. Clean CI, independent reviews and integration remain with the coordinator.

Merged `feature/evidence-ingestion` at `e03b3d7` into `aa28195`, retaining the contention tests and ticket 04 lifecycle module. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 259.455 s. All 20 evidence tests passed, including eight lifecycle tests. Clean CI and independent reviews remain with the coordinator.

Clean CI passed full verification and Docker checks on commit
`94c990a0f701fa8a3f9fb24d3c54781e26243ca9`. The receipt’s `target_tip`
`e03b3d7b9ae27b2f91e9495961865599113f3ecc` was the destination branch tip
before feature/evidence-ingestion fast-forwarded to the tested commit.
Independent Standards and Spec reviews
each reported zero findings. CodeRabbit passed. The review receipt passed
before and after integration.
