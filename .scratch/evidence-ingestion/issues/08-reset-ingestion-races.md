# 08: Protect resets against concurrent ingestion

**What to build:** Protect newly accepted evidence from an older confirmation and keep cleared evidence from returning through retries.

Blocked by: 01 Accept an authenticated evidence contribution, 07 Reset evidence safely

Status: ready-for-agent

User stories: 12, 13, 16, 26, 27, 29, 30

- [ ] Invalidate review on every intervening change to that combination, including reset and recreation with identical values. Unrelated submissions leave confirmation valid.
- [ ] Race ingestion and confirmation using independent HTTP clients. Verify that new evidence survives and stale confirmation cannot clear it. Surface conflicts for fresh review in Chromium.
- [ ] After reset, deletion and name reuse, previously accepted keys still produce duplicate confirmation, including with invalid replacement input. Verify no cleared totals return.
- [ ] Accept previously unseen delayed contributions after reset only while eligible. Verify renewed deletion protection and exact post-reset totals.
