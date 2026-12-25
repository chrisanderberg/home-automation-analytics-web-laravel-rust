# 13: Rehearse the complete operator journey

**What to build:** Guide the operator through a complete synthetic evidence lifecycle using the isolated trial command and real authenticated sender requests.

Blocked by: 04 Enforce experiment lifecycle during ingestion, 06 Filter and refresh evidence, 08 Protect resets against concurrent ingestion

Status: resolved

Branch: t3/implement-evidence-ingestion-issue-13
Base: feature/evidence-ingestion a044b15ed01d350f8cc43ca574f081cea2265d7d

User stories: 18, 19, 21, 22, 24, 25, 26, 28, 29, 30, 35

- [x] Discover identifiers and contribute through the authenticated API without exposing credentials or requiring handwritten JSON. Keep retry keys available privately for guided steps.
- [x] Walk through inspecting existing totals, submitting, refreshing, filtering and retrying. Verify accumulation, duplicate rejection and preservation of filters through refresh and reset.
- [x] Archive a definition, observe rejection of a fresh contribution, reset archived evidence and check deletion eligibility. Retry an accepted key and show that cleared totals stay clear.
- [x] Restart the trial and verify retained state and duplicate protection. Distinguish a combination reset from resetting the entire trial. Extend launcher and browser checks for isolation and privacy, and document the operator acceptance walkthrough.

## Implementation verification

- The launcher test first failed on the missing send command, then passed in 2.888 s. It checks private diagnostics, isolated retry state, restart and whole-trial reset. Rejected authentication initially lacked retry guidance and passed after correction in 1.111 s.
- The rehearsal first failed on missing start guidance. The mobile journey and desktop restart then passed in 3.900 s with the real sender. See [operator walkthrough](../../../docs/trial.md#rehearse-evidence-ingestion).
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./setup --parallel` succeeded. The feature tip remained at the claimed base. `./verify full` passed in 345.05 s on 7c0255bf2473d341b499b8a4ec5b2703e431e9b6 including formatting, Clippy, 85 Rust tests, frontend checks and build, both Chromium viewports and 176 tooling tests. Clean CI, reviews, integration and acceptance remain with the coordinator.
- Spec passed. Addressed the Standards finding “Mysterious Name” by renaming the argument in `run()` to `databaseOrTrialRoot`. Behavior is unchanged. The feature tip remained at the original base. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 295.53 s, including 176 tooling tests in 249.789 s.
- Merged feature/evidence-ingestion at a7f0cc823f000b1273cb6873a9eb60f1d8e2ef9e without conflicts, preserving the Standards rename. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed on 0099c07313b4eb736a66362e6d9263323f7a0496 in 238.98 s. All 176 tooling tests passed in 192.050 s, including the guided mobile rehearsal and desktop restart.
- Addressed CodeRabbit’s interruption finding. The launcher regression failed only for discovery during a fresh send with an earlier accepted key (1.109 s). The sender now advises send again before saving a pending key and retry after saving it or interrupting a retry. Three focused tests passed in 4.140 s, including private diagnostics and acceptance of the saved contribution on retry. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 237.19 s including 177 tooling tests in 191.940 s.
- Addressed both follow-up CodeRabbit findings. The pending guard regression failed in 1.021 s and passed with the named retry command in 1.181 s. Losing buffered acceptance output to `/dev/full` failed the recovery test in 0.970 s. Submission now retains retry guidance through acknowledgment, and the named retry returned **Duplicate**. Four focused launcher tests passed in 6.295 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 240.41 s including 178 tooling tests in 195.174 s.
- Addressed the Spec and Standards findings. Both launcher Ctrl+C cases first exited successfully (1.388 s). They now exit nonzero and name the trial in the recovery command. Discovery advises send, while an interrupted acknowledgment advises retry and the saved key returns **Duplicate**. The regression passed in 0.959 s. Sender tests share one privacy assertion and separately check the injected diagnostic with a sanitized failure message. Five focused tests including server shutdown passed in 7.475 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 241.09 s including 179 tooling tests in 196.070 s.
- Addressed CodeRabbit’s listener recovery finding. Both post-discovery ownership failures lacked named retry guidance (1.236 s). The launcher regression passed in 2.173 s, checking private diagnostics, no request write, acceptance after restart and duplicate recognition on replay. A stopped trial also lacked the named retry command (1.496 s). Both paths now direct the operator to restart and retry the same trial. Eight focused tests passed in 10.055 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 241.78 s including 180 tooling tests in 196.996 s.
- Addressed CodeRabbit’s sender assertion finding. A 36-character synthetic marker appeared in the assertion failure (0.223 s). Passing a boolean to unittest preserved the diagnostic and hid the marker (0.256 s). Checked related launcher and browser sender failures for the same leak. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 242.25 s including 181 tooling tests in 197.260 s.
- Addressed both CodeRabbit follow-ups. Ctrl+C immediately after publishing the pending record reproduced the wrong command (1.117 s). The launcher now checks for that record on interruption. The regression covers both sides of publication and acceptance with an earlier accepted key. Swapping the transition increments passed the old rehearsal (two focused tests in 4.807 s) and failed both revised viewports at “Transitions to acceptable” (2.846 s). Both widths now check the target row and each labeled metric initially, after acceptance, after retry and after archive rejection, then complete reset and restart. With correct increments restored, 10 focused tests passed in 15.891 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 251.02 s including 183 tooling tests in 204.967 s.
- Spec passed. Addressed the Standards finding “Duplicated Code” with one shared assertion for exactly one named recovery command across four launcher failure paths. The failure message omits matched values. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 248.00 s including 183 tooling tests in 203.207 s.
- Addressed CodeRabbit’s full-range finding in the Docker recovery check from integrated ticket 11. Omitting the second synthetic submission exposed totals on failure (11.481 s). With exact totals derived from copy counts and a boolean assertion, the same mismatch failed with a fixed message and no totals (11.349 s). A forced deletion error mismatch likewise exposed the validation response (14.579 s) and then failed privately (14.398 s). Checked adjacent launcher and browser sender diagnostics. Restored both probes and ran the focused recovery test successfully in 14.275 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 248.42 s including 183 tooling tests in 203.636 s.
- Addressed the Spec and Standards follow-ups. The launcher regression failed on lost rejection guidance (1.260 s) and passed in 1.352 s. Ctrl+C after removing a rejected pending key no longer suggests replaying the earlier accepted key. Interruption before removal and cleanup failure retain rejection guidance and name the pending retry. Each case verified the earlier key still returns **Duplicate**. Seven launcher tests passed in 9.689 s. Recovery and lifecycle now share the privacy-safe totals comparison on Installation. Three focused recovery, lifecycle and privacy tests passed in 35.772 s. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 248.05 s including 184 tooling tests in 203.260 s.

## Integration

Clean CI passed full verification and Docker checks for
`6d19c8a773363acb4ed954074b30e36b10080bc1`. Independent Standards and Spec
reviews each reported zero findings. CodeRabbit passed. The review check
passed before and after fast-forwarding `feature/evidence-ingestion`.

## Assembled feature correction

- Addressed CodeRabbit’s stale directory lock finding. A synthetic sender paused before flock, then incorrectly submitted to a retired and recreated trial (red in 0.803 s). The launcher now checks the locked directory against the current name before accessing sender state. Reset, retirement and interrupted cleanup take the directory lock under the trial lock. Five focused launcher tests passed in 13.431 s, including a check that the replacement trial had nothing to retry.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 249.65 s including 85 Rust tests, frontend checks and build, both Chromium viewports and 185 tooling tests in 205.262 s.
- Resolved the Standards duplication finding by sharing filter selection and persistence checks with `option:checked`. Each journey still specifies its own archive states and checks them at the same points.
- With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed in 248.96 s including 85 Rust tests, frontend checks and build, Chromium at 1280×800 and 375×812, and 185 tooling tests including trial checks in 204.007 s.
