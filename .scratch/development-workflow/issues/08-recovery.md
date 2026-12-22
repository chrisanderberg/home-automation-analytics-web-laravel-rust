# 08: SQLite backup and restoration

**What to build:** Recover a household installation from a verified backup.

Blocked by: 07

Status: ready-for-agent

- [ ] Produce a consistent SQLite backup outside the live volume and verify integrity. Document upgrade, key retention and recovery.
- [ ] Restore to an empty disposable volume and compare synthetic records. Reject damaged backups without altering existing data.
- [ ] Require explicit confirmation before replacing production data. Coordinate writes and retain a recovery path on failure.

## Comments
