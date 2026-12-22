# 08: SQLite backup and restoration

**What to build:** Recover a household installation from a verified backup.

Blocked by: 07

Status: resolved

- [x] Produce a consistent SQLite backup outside the live volume and verify integrity. Document upgrade, key retention and recovery.
- [x] Restore to an empty disposable volume and compare synthetic records. Reject damaged backups without altering existing data.
- [x] Require explicit confirmation before replacing production data. Coordinate writes and retain a recovery path on failure.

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

Standards and Spec reviews of 4132f61 returned zero findings. CodeRabbit
blocked on two minor findings. A syscall trace of the synthetic snapshot
test confirmed the missing directory sync. The corrected trace showed
file fsync, successful link, destination directory fsync and overwrite
refusal on retry. Both strengthened busy checks initially failed because
the helper discarded stderr. They now verify the lock message, absence
of a new archive and retention of a changed live row after each refusal.
Passed ./verify full (36 tooling tests and both browser viewports), all
four disposable recovery tests under strace and five deployment probes.
Fresh reviews and integration remain pending.

Standards and Spec reviews of a568a42 reported zero findings. CodeRabbit
reported one minor issue with quoted empty keys and trailing comments in
the shared setup and trial helper. Both quote styles reproduced HTTP 500
during setup. The helper now ignores trailing comments when checking
for empty keys. ./verify focused tooling commented_quoted_keys passed,
including byte-for-byte preservation of valid quoted keys on rerun.
./verify full passed both Chromium viewports and 37 tooling tests.
Fresh reviews and integration remain pending.

Integrated 142617655cb91c7a44a2e95aa8a46bbd1320d707 into
feature/development-workflow by fast-forward from 2c31701. Independent
Standards and Spec reviews each reported zero findings. CodeRabbit passed
at the info threshold with zero findings. ./verify full passed with both
Chromium viewports and 37 tooling tests. Four Docker recovery tests and
five deployment probes passed for the recovery changes. Verified external
backup integrity, documented upgrade and key retention steps, synthetic
data recovery into an empty volume, safe refusal of damaged backups,
explicit replacement confirmation, exclusive access and rollback data.
