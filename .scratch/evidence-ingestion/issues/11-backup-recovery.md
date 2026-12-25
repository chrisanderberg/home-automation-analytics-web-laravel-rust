# 11: Recover evidence from consistent backups

**What to build:** Let operators recover evidence and duplicate protection together using the existing manual backup and restore workflow.

Blocked by: 01 Accept an authenticated evidence contribution

Status: claimed

Branch: t3/implement-evidence-recovery

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 13, 32, 33

- [x] Take a consistent synthetic snapshot after an accepted contribution, accept another key afterward, then restore the snapshot into an isolated installation.
- [x] Verify restored totals, rejection of a pre-snapshot duplicate and acceptance of a key absent from the snapshot. Confirm restored evidence continues to protect its definitions.
- [x] Extend Docker recovery checks and document pausing senders, coordinating resumption and the loss of later acknowledgments and keys. Explain that discarded contributions may be unrecoverable. Keep backup artifacts private.

## Implementation and verification

The manual workflow keeps totals and the unlinked key registry in the same SQLite snapshot. Verification now requires the registry when its migration is present. Earlier migration prefixes remain supported. The recovery guide covers pausing senders, lost acknowledgments, private archives and coordinated retries.

Red — Docker accepted a backup with the migrated registry missing. The first inspection request also received 409 from the deployed Inertia asset version check. The original test read the initial Evidence page as a fresh visit.

Green — `./setup --parallel`, `python3 -B tests/recovery.py` (16 tests), `./verify full` and `git diff --check` passed. In a disposable Compose installation the test replaces the stopped database with the snapshot, checks all four totals and deletion protection for all three definitions, then verifies the earlier key is a duplicate and the later key adds exactly once.

After merging `feature/evidence-ingestion` at `e03b3d7`, the focused Docker check reproduced HTTP 409 on an unversioned Inertia GET. It now retries once with the returned `X-Inertia-Version` and checks the Evidence JSON props independently of HTML markup.

With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `python3 -B tests/recovery.py -k restore_evidence` passed (121.09 s) and `./verify full` passed (348.98 s). `git diff --check` passed.

Clean CI, independent reviews and integration pending with the coordinator.
