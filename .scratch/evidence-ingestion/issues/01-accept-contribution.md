# 01: Accept an authenticated evidence contribution

**What to build:** Let a sender discover an active combination and contribute aggregate measurements once, even when the acknowledgment is lost.

Blocked by: None (can start immediately)

Status: claimed

Branch: t3/implement-ticket-01

Base: feature/evidence-ingestion at 9dfa895c5f6f9bfdd100d0940f4e14f8f1d1edaa

User stories: 1, 2, 4, 5, 6, 7, 8, 11, 12, 13, 14

- [x] Share discovery’s installation bearer credential. Missing or short configuration disables both APIs with 503 while browser management works. Reject unauthorized requests with 401 before consulting accepted keys.
- [x] Accept one contribution through the versioned evidence endpoint using discovered identifiers and a sender-generated UUIDv4 Idempotency-Key. Add the four increments only to the explicit combination. Treat absent totals as zero and preserve existing aggregates.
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
