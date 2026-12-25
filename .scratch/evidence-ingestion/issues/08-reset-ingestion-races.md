# 08: Protect resets against concurrent ingestion

**What to build:** Protect newly accepted evidence from an older confirmation and keep cleared evidence from returning through retries.

Blocked by: 01 Accept an authenticated evidence contribution, 07 Reset evidence safely

Status: resolved

Branch: t3/evidence-ingestion-08
Base: feature/evidence-ingestion 6b3ff323435287f532423454c453fe05facd9035

User stories: 12, 13, 16, 26, 27, 29, 30

- [x] Invalidate review on every intervening change to that combination, including reset and recreation with identical values. Unrelated submissions leave confirmation valid.
- [x] Race ingestion and confirmation using independent HTTP clients. Verify that new evidence survives and stale confirmation cannot clear it. Surface conflicts for fresh review in Chromium.
- [x] After reset, deletion and name reuse, previously accepted keys still produce duplicate confirmation, including with invalid replacement input. Verify no cleared totals return.
- [x] Accept previously unseen delayed contributions after reset only while eligible. Verify renewed deletion protection and exact post-reset totals.

## Implementation verification

- Tickets 01 and 07 already supplied the required behavior. Temporarily bypassing the freshness comparison made the identical-replacement test fail with 302 instead of 422. Restoring the original handler made it pass. No application changes remain.
- Five focused Rust HTTP tests passed in 0.21 s against disposable SQLite databases. The race checks both permitted outcomes and replays the stale confirmation. The other tests cover identical replacement, unrelated ingestion, permanent retries, eligibility and renewed protection.
- The disposable Chromium runner generates a separate temporary API token per viewport. Both desktop and mobile journeys submitted evidence during review, saw the conflict, reviewed all four updated totals and confirmed a successful reset that persisted after reload. Focused browser verification passed in 52.798 s.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./setup --parallel` passed in 89.14 s and `./verify full` passed in 274.08 s on `56e51ec5b8965faf36ffeea388e0384bf2c16915`. Checks included formatting, Clippy, 85 Rust tests, frontend checks and build, both Chromium viewports and 174 tooling tests. The feature tip remained at the claimed base. Clean CI, reviews and integration remain with the coordinator.

## Integration

Fast-forwarded feature/evidence-ingestion to ff82b57470c72745264093914af4bd6e63f1c12f.
Clean CI passed full verification and Docker checks. Standards and Spec
each reported zero findings. CodeRabbit passed. Review checks passed
before and after integration.
