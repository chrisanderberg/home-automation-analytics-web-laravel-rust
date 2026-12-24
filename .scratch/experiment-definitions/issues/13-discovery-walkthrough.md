# 13: Discovery acceptance walkthrough

**What to build:** Run a command against a live synthetic trial to see how discovery follows an operator rename.

Blocked by: 07, 12

Status: claimed

Base: feature/experiment-definitions 48519f03d1d38da235b24ccbfb90b3032e9c7085

Branch: t3/experiment-discovery-walkthrough

User stories: 16, 30, 31, 33, 35, 37, 38

- [x] Authenticate privately, list controls and discover a complete experiment. Guide the operator through a browser rename and show that the new name resolves to the original identifier.
- [x] Show readable results and actionable failures without exposing tokens, private headers or raw request logs. Use only the intended trial and keep the API read-only.
- [x] Verify the command against an isolated running trial before and after a rename, including failure handling and credential privacy. Document the steps and expected output.

## Comments

### Implementation and verification

- Confirmed 07 and 12 resolved. Claimed at the assigned feature tip and ran `./setup --parallel`. Checked the installed Laravel for Rust 0.4.0 configuration, routing and testing guides.
- Red then green through the public launcher. Missing trials first failed with an unrecognized action. The browser journey then failed for missing experiment output. Early Enter and rejected authentication each failed for missing recovery guidance before their fixes. All four tests passed with `TMPDIR=/var/tmp ./verify focused tooling test_discovery` (4.734 s).
- A disposable local populated trial lists controls and the Garden lights experiment over authenticated HTTP. Chromium at 375×812 renamed Timer to Clock. The command looked up Clock and matched the original identifier. Tests cover missing, empty and stopped trials, premature Enter, EOF, rejected credentials and private output. See docs/trial.md for steps, expected results and reset.
- Discovery runs before any launcher cleanup. Only local populated servers receive the per-run credential. The private session becomes available after readiness, and the command checks the serving process still holds the session lock after connecting. No API writes or production changes.
- Merging feature/experiment-definitions reported already up to date at 48519f03. Verified 6fecccc1332af8c7af57f40ca2547c95949dd08a. `TMPDIR=/var/tmp taskset -c 12-15 ./verify full` passed in 488,900 ms including 32 Rust tests, frontend checks, browser journeys and 166 tooling tests including interrupted reset and isolation. Concurrent `./verify docker` passed in 540,699 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Combined verification span was 541,116 ms.
- Only this ticket changed after verification. Remains claimed for coordinator CI and independent reviews.
