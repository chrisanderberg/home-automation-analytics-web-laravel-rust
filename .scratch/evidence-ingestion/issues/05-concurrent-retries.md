# 05: Guarantee safe concurrent submissions and retries

**What to build:** Let independent senders contribute concurrently and recover from uncertain responses without losing or double-counting measurements.

Blocked by: 01 Accept an authenticated evidence contribution

Status: ready-for-agent

User stories: 11, 12, 14, 15, 16, 17

- [ ] Simultaneous submissions of one key add at most once across combinations. Concurrent distinct keys accumulate exactly once each without overwriting totals.
- [ ] Allow up to five seconds for SQLite write access. On persistent contention return 503 temporarily_unavailable with Retry-After, distinct from disabled configuration. Return a sanitized 500 for unexpected internal failure.
- [ ] Prove through shared-database HTTP tests that a failed first attempt leaves all totals unchanged and the key reusable. Retry a lost response with the same key and verify duplicate confirmation and unchanged totals.
- [ ] Exercise contention recovery and verify precise totals through public behavior using synthetic clients.
