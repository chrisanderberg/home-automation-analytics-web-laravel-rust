# 08: SQLite backup and restoration

**What to build:** Recover a household installation from a verified backup.

Blocked by: 07

Status: claimed

- [ ] Produce a consistent SQLite backup outside the live volume and verify integrity. Document upgrade, key retention and recovery.
- [ ] Restore to an empty disposable volume and compare synthetic records. Reject damaged backups without altering existing data.
- [ ] Require explicit confirmation before replacing production data. Coordinate writes and retain a recovery path on failure.

## Comments

Claimed on workflow/08 at f16bd11. Tested the operator commands against
isolated Compose projects using generated keys and synthetic records.
Initial failures showed missing commands, missing replacement support,
maintenance allowed during service and acceptance of an unrelated database.
The commands now verify SQLite and ZIP integrity, lock the volume with the
entrypoint and preserve a checked previous snapshot before confirmed
replacement. Documented key retention, upgrades and offline recovery.

Passed ./setup --parallel, ./verify full (including both Chromium viewports
and 30 tooling tests), python3 -B tests/deployment.py (five probes) and
python3 tests/recovery.py (four Docker tests). Verified private output and
overwrite refusal, fresh-volume recovery, rejection of damaged archives
and missing migration history, explicit replacement and rollback contents
with WAL enabled, and exclusion while serving. Only disposable projects
were used. Independent reviews, CodeRabbit and integration remain pending.

Independent Standards and Spec reviews of 5a0623c each reported zero
findings. Merged feature/development-workflow at 2c31701 into workflow/08
without conflicts at e0d12fa. Repeated ./setup --parallel and ./verify full
successfully, including both Chromium viewports and 36 tooling tests.
All four disposable Docker tests in python3 -B tests/recovery.py passed
against the rebuilt image. All five python3 -B tests/deployment.py probes
also passed. Fresh reviews and integration remain pending.
