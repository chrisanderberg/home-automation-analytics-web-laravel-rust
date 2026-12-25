# 09: Measure storage growth and document capacity

**What to build:** Help operators estimate persistent storage needs from reporting frequency and the number of combinations.

Blocked by: 01 Accept an authenticated evidence contribution

Status: claimed

Branch: t3/durable-evidence-growth

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 33, 34

- [x] Use the trial or Docker verification boundary to send a reproducible synthetic workload with increasing numbers of distinct accepted keys for one fixed combination.
- [x] Measure baseline and durable database growth at documented sample sizes. Distinguish measured results from projections and account for SQLite allocation variability.
- [x] Publish practical estimates by frequency and combination count. Explain permanent key retention through reset and deletion, the implications for backups and the limits of the estimates. Keep credentials and individual submissions out of results.

## Implementation and verification

- Added a disposable workload to the Docker deployment suite and linked [operator capacity guidance](../../../docs/evidence-storage.md) from the README. The test checks HTTP acceptance and measures closed SQLite backup files without reading registry internals.
- `./setup --parallel` passed. The initial test failed at the first target with zero accepted keys instead of 1,000. After adding the authenticated workload, `python3 -B tests/deployment.py Deployment.test_evidence_storage_growth` passed in 55.916 seconds. The full native deployment suite passed all eight tests in 79.76 seconds.
- Both runs started at 184,320 bytes. At 10,000 distinct accepted keys the snapshots grew by 462,848 and 466,944 bytes. The guide includes intermediate samples, allocation variability, annual projections and backup implications.
- The feature tip remained at eee610e. `./verify full` passed in 540 seconds with 61 Rust tests, frontend checks and build, desktop and mobile Chromium and 174 tooling tests. Clean CI, independent reviews and integration remain with the coordinator.
