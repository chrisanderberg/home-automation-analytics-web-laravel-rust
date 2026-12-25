# 11: Recover evidence from consistent backups

**What to build:** Let operators recover evidence and duplicate protection together using the existing manual backup and restore workflow.

Blocked by: 01 Accept an authenticated evidence contribution

Status: claimed

Branch: t3/implement-evidence-recovery

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 13, 32, 33

- [ ] Take a consistent synthetic snapshot after an accepted contribution, accept another key afterward, then restore the snapshot into an isolated installation.
- [ ] Verify restored totals, rejection of a pre-snapshot duplicate and acceptance of a key absent from the snapshot. Confirm restored evidence continues to protect its definitions.
- [ ] Extend Docker recovery checks and document pausing senders, coordinating resumption and the loss of later acknowledgments and keys. Explain that discarded contributions may be unrecoverable. Keep backup artifacts private.
