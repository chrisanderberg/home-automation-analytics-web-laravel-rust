# 11: Recover evidence from consistent backups

**What to build:** Let operators recover evidence and duplicate protection together using the existing manual backup and restore workflow.

Blocked by: 01 Accept an authenticated evidence contribution

Status: resolved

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

Merged `feature/evidence-ingestion` at `a044b15` without conflicts. The snapshot includes the freshness column and triggers, and the earlier-history fixture removes the freshness migration before dropping totals. The existing synthetic submissions satisfy strict validation. No compatibility edits were needed.

With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `python3 -B tests/recovery.py -k restore_evidence` passed (15.349 s). The additional Docker checks for earlier migration history, suspended experiment upgrade and missing contribution registry passed together (109.983 s). `./verify full` passed unchanged (274.545 s) after two tooling failures. The setup rerun smoke request timed out in the first run (327.292 s), and checkout setup returned 1 in the inherited base path test in the second (264.286 s). `git diff --cached --check` passed.

Merged ticket 10 from `feature/evidence-ingestion` at `c01f47f` without conflicts. No recovery changes were needed. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 230.425 s, including 174 tooling tests in 185.371 s. `git diff --cached --check` passed.

Clean CI passed full verification and Docker checks, including 16 recovery tests. Independent Standards and Spec reviews each reported zero findings. CodeRabbit passed. Review checks passed before and after fast-forwarding `feature/evidence-ingestion` to `e19c46c8c2e56a30bbc7cb3571828a7f50182e4a`.
