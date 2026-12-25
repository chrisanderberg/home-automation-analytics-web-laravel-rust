# 13: Rehearse the complete operator journey

**What to build:** Guide the operator through a complete synthetic evidence lifecycle using the isolated trial command and real authenticated sender requests.

Blocked by: 04 Enforce experiment lifecycle during ingestion, 06 Filter and refresh evidence, 08 Protect resets against concurrent ingestion

Status: claimed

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
