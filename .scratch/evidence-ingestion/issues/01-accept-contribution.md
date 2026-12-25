# 01: Accept an authenticated evidence contribution

**What to build:** Let a sender discover an active combination and contribute aggregate measurements once, even when the acknowledgment is lost.

Blocked by: None (can start immediately)

Status: resolved

Branch: t3/implement-ticket-01

Base: feature/evidence-ingestion at 9dfa895c5f6f9bfdd100d0940f4e14f8f1d1edaa

User stories: 1, 2, 4, 5, 6, 7, 8, 11, 12, 13, 14

- [x] Share discovery’s installation bearer credential. Missing or short configuration disables both APIs with 503 while browser management works. Reject unauthorized requests with 401 before consulting accepted keys.
- [x] Accept one contribution through the versioned evidence endpoint using discovered identifiers and a sender-generated UUIDv4 Idempotency-Key. Add the four increments only to the explicit combination. Start missing stored aggregates at zero and preserve existing aggregates. Require all four request increments exactly once, with explicit zeros for unchanged measurements and at least one positive increment.
- [x] Commit totals and key together before returning empty 204. Keep only accepted identifiers in a permanent, unlinked registry. Discard payloads and keep requests out of logs.
- [x] After authentication and key validation, recognize a key regardless of UUID letter case before inspecting the body or combination. Return 409 duplicate_contribution even for changed input. A fresh key with identical measurements adds again.
- [x] Exercise discovery, submission and retry through Rust HTTP tests using disposable SQLite and synthetic data. Verify persistence through independent requests and existing deletion protection without depending on the Evidence page.

## Implementation and verification

Shared the installation credential and separated discovery input loading from authentication. Evidence middleware checks the UUIDv4 key before Laravel extracts JSON. SQLite rechecks the key under the write lock and commits the guarded aggregate update and identifier together. The forward migration adds only an unlinked identifier registry. The endpoint emits no request logs.

Rust HTTP tests use separate application instances against one migrated disposable SQLite file. They check deletion protection and exact addition by filling remaining capacity and attempting one further unit per total. This keeps the checks independent of storage layout and the Evidence page.

Red tests exposed the absent endpoint (404), absent deletion protection, retry and fresh-key insert failures (500), and a rejected increment returning 500. The focused discovery and evidence suites then passed. Setup passed. The first full run stopped at Clippy after 25.578 s. Removed a redundant result wrapper.

Detailed validation and OpenAPI publication, lifecycle errors, contention handling and reset freshness remain with tickets 03, 04, 05 and 07 respectively. Independent review, CI and integration pending with the coordinator.

Final `./verify full` passed in 227.209 s with formatting, warning-free Clippy, 56 Rust tests, frontend type and style checks, build, desktop and mobile Chromium and 174 tooling tests. The feature tip remained at the recorded base.

Merged feature/evidence-ingestion at 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be into the ticket branch, retaining the original base above. Resolved the shared evidence handler with both inspection and submission. A new HTTP test observed 404 before inspection was merged, then confirmed that 204 followed by 409 leaves one inspected row with the exact four submitted totals. All five evidence tests passed.

After the merge, `./verify full` passed in 267.04 s with formatting, Clippy, 57 Rust tests, frontend checks and build, Chromium and 174 tooling tests.

Ticket CI on cf1e84a passed full verification but failed two Docker recovery tests. Reproduced both failures at backup. The synthetic pre-totals installations retained the later registry migration, leaving a gap in migration history. Updated only the fixture to remove the registry and its migration before reverting totals. Both focused recovery tests passed in 31.512 s. Production recovery behavior remains unchanged.

Spec review passed. Addressed the three Standards findings by renaming both checks to `is_accepted`, checking the original JSON object before Laravel typed validation of nonnegative increments, and sharing the 409 and 500 responses between middleware and handler. Authentication and accepted-key lookup still precede body extraction.

The new HTTP regression test failed in 2.793 s when a positional array returned 204. All six focused evidence tests passed in 4.219 s after the fix. The regression covers repeated fields, positional arrays and reuse of the rejected key. The negative increment test also checks the exact JSON error.

After Standards fixes, `./verify full` passed in 255.29 s, including 58 Rust tests, frontend checks and build, desktop and mobile Chromium and 174 tooling tests. The feature tip remained at 13e704f. Clean CI, re-review and integration remain with the coordinator.

Addressed both remaining Standards findings. Moved the private parser below `store` and named it `parse_contribution`. Decoding failures and `Acceptance::InvalidPayload` now share one `invalid_payload()` response following the discovery handler pattern.

All six evidence HTTP tests passed before and after the refactor (0.531 s and 3.419 s). `./verify full` passed in 224.97 s including 174 tooling tests. The feature tip remained at 13e704f. CI, re-review and integration remain with the coordinator.

## CodeRabbit review

Disputed the suggestion to default omitted increments to zero. The [request contract](../spec.md#L58) rejects omissions and [allows explicit zeros](../spec.md#L71). The [glossary](../../../GLOSSARY.md#L119) defines a contribution as exactly four increments. The [addition rule](../spec.md#L77) initializes missing stored totals only. Kept all four fields required without Serde defaults. The HTTP test omits each increment in turn, checks 422 invalid_payload and then submits three explicit zeros and one positive increment with the same key.

Added a mixed overflow case. The first three increments fit and the last exceeds the remaining capacity. After 422 aggregate_overflow, inspection shows all four original values. Retrying the same key with the final increment reduced to one returns 204.

Converted every evidence HTTP test to the argument-free async form of `#[laravel::test]` documented in Laravel for Rust 0.4.0. Each test retains two independent clients sharing its own disposable SQLite file. All eight tests passed in 2.080 s with `cargo test --test evidence`. Both new cases passed against existing behavior without application changes.

`./verify full` passed in 238.68 s, including 60 Rust tests, frontend checks and build, Chromium and 174 tooling tests. The feature tip remained at 13e704f. CI and repeat review remain with the coordinator.

Merged feature/evidence-ingestion at 0d24f0fa887339073177296e197e4751a6e0d450. The inspection snapshot and filters match ticket 06, and submission matches ticket 01. The first verification stopped at Clippy after 2.302 s because the merged imports omitted Uuid. Restored the explicit import.

`./verify full` passed in 234.716 s with formatting, Clippy, 61 Rust tests, frontend checks and build, desktop and mobile Chromium and 174 tooling tests. Independent CI and reviews remain with the coordinator.

## Review receipt correction

Both review axes and CI full passed on 00150ad. Docker verification was interrupted for this change. CodeRabbit reported zero findings, but its CLI omitted the old discovery.rs path from the rename, so the review receipt was rejected.

Returned load_lookup to discovery.rs and updated the middleware exports. Shared authenticate_analytics remains in analytics.rs. The diff against 9dfa895 contains no renames or deletions. Review tooling and HTTP behavior are unchanged.

All 28 tests in `cargo test --test discovery --test evidence` passed before and after the refactor (0.600 s and 5.662 s). `./verify full` passed in 232.51 s, including 174 tooling tests. The coordinator owns repeat CI and review.

Clean CI passed full verification and Docker for `6c5af158f10e4d08847ca800f336c620435110cf`. Standards and Spec each reported zero findings. CodeRabbit passed. The review receipt passed before and after fast-forward to `feature/evidence-ingestion`.
