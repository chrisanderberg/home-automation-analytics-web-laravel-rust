# 09: Measure storage growth and document capacity

**What to build:** Help operators estimate persistent storage needs from reporting frequency and the number of combinations.

Blocked by: 01 Accept an authenticated evidence contribution

Status: ready-for-agent

User stories: 33, 34

- [ ] Use the trial or Docker verification boundary to send a reproducible synthetic workload with increasing numbers of distinct accepted keys for one fixed combination.
- [ ] Measure baseline and durable database growth at documented sample sizes. Distinguish measured results from projections and account for SQLite allocation variability.
- [ ] Publish practical estimates by frequency and combination count. Explain permanent key retention through reset and deletion, the implications for backups and the limits of the estimates. Keep credentials and individual submissions out of results.
