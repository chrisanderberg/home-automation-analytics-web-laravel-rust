# 12: Empty and populated operator trials

**What to build:** Launch isolated experiments for first-time setup and for exploring editable and protected definitions.

Blocked by: 09

Status: resolved

Base: feature/experiment-definitions b3c3fddb63e58e1d021f91b2c0f746358b4bb875

Branch: t3/operator-trial-scenarios

User stories: 22, 23, 28, 37

- [x] Offer an empty collection and a populated scenario with ready, incomplete and archived controls plus editable and evidence-protected definitions. Keep trial data and credentials private and out of production.
- [x] Retain each trial across restarts. Reset only the selected trial to its own initial state without disturbing other trials or the existing lighting example.
- [x] Exercise both named trials through the launcher, verify visible state, isolation, restart, reset and retirement, and document a synthetic walkthrough with expected outcomes.

## Comments

### Implementation and verification

- Confirmed 09 resolved and claimed at the assigned base. Ran `./setup --parallel`. The feature tip was already merged.
- Red then green at the public launcher. The empty test failed with an unrecognized option, then passed restart, reset and retirement. The populated test failed with an invalid choice, then passed concurrent HTTP isolation and reset.
- The first start selects the scenario explicitly. Existing lighting trials keep their names and model selections. Only the local launcher writes synthetic examples, after migration and before serving. No production seeds or public fixture routes.
- Chromium exercises both trials at 1280×800 and 375×812. The mobile journey creates Test fan and renames Timer. Restart retains edits and reset restores the selected scenario. See docs/trial.md for the walkthrough.
- First full run caught a missing comma in the launcher error hint. Corrected it and passed the focused scenario test (13 s), `./verify full` (247 s) and `./verify docker` (672 s). Docker, focused and full checks overlapped. Awaiting independent reviews.

### Standards correction

- Spec review was clean. Addressed the Standards warning by selecting scenario or lighting guidance before a single print, server wait and failure handler. Preserved the launcher wording.
- Merging feature/experiment-definitions reported already up to date at b3c3fddb. Passed `./verify full` including the public launcher tests (312 s) and `./verify docker` (491 s) in parallel.

### Integration

- Independent full CI (157 tooling tests) and Docker CI (25 tests) passed with `TMPDIR=/var/tmp taskset -c 0-7` after temporary storage quota errors and intermittent fixture startup failures. The cause of the startup failures remains unconfirmed.
- Standards cleared the duplicate launcher handling after correction. Final Standards, Spec and CodeRabbit reviews reported zero findings.
- Fast-forwarded feature/experiment-definitions to 483822e773f8aa32d151e1c9ce4452179ba0af3a. Ticket review passed on both checkouts before this update. The retirement guard retained the unregistered checkout.
