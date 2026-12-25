# 01: Accept an authenticated evidence contribution

**What to build:** Let a sender discover an active combination and contribute aggregate measurements once, even when the acknowledgment is lost.

Blocked by: None (can start immediately)

Status: ready-for-agent

User stories: 1, 2, 4, 5, 6, 7, 8, 11, 12, 13, 14

- [ ] Share discovery’s installation bearer credential. Missing or short configuration disables both APIs with 503 while browser management works. Reject unauthorized requests with 401 before consulting accepted keys.
- [ ] Accept one contribution through the versioned evidence endpoint using discovered identifiers and a sender-generated UUIDv4 Idempotency-Key. Add the four increments only to the explicit combination. Treat absent totals as zero and preserve existing aggregates.
- [ ] Commit totals and key together before returning empty 204. Keep only accepted identifiers in a permanent, unlinked registry. Discard payloads and keep requests out of logs.
- [ ] After authentication and key validation, recognize a key regardless of UUID letter case before inspecting the body or combination. Return 409 duplicate_contribution even for changed input. A fresh key with identical measurements adds again.
- [ ] Exercise discovery, submission and retry through Rust HTTP tests using disposable SQLite and synthetic data. Verify persistence through independent requests and existing deletion protection without depending on the Evidence page.
