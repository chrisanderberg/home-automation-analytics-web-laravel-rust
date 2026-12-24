# 15: Interactive landing page and complete workflow rehearsal

**What to build:** Let the operator explore how a different definition of success changes a synthetic lighting decision.

Blocked by: 06, 12, 13, 14

Status: claimed

- [x] Replace the welcome page with the application name, purpose and one meaningful React and Inertia interaction. Clearly identify synthetic trials.
- [x] Demonstrate red and green tests, responsive keyboard interaction, isolated trials, Docker persistence, both review levels and clean CI.
- [x] Present a resettable walkthrough. Reverify feedback changes and record operator acceptance separately from authorization to merge.
- [x] After authorization, integrate, push main, monitor hosted checks and record the result. Keep production deployment separate.

## Comments

Claimed in workflow/15 from 0a11e10 after 06, 12, 13 and 14 resolved.

The landing page compares two synthetic models across all days. Inertia
supplies illustrative stationary acceptability scores. Choosing ±30 min
instead of ±5 min moves Fixed time from second to first. The window is
local to the page. The named trial banner identifies the saved model.
See [the walkthrough](../../../docs/trial.md).

- `./verify focused rust welcome` failed on the missing control prop and
  passed with the example and both sets of scores.
- `./verify focused browser welcome` failed at the missing lighting heading
  and passed at 1280×800 and 375×812 with visible keyboard focus, reversed
  ranks and restoration. Local Chromium inspection also checked touch
  input and layout at 320, 375, 768 and 1280 pixels.
- `./verify focused tooling test_identifiable_trial` failed on the missing
  window instructions and passed after updating the launcher.
- Two disposable loopback trials used separate URLs. Fixed time survived
  restart. Reset restored Sunset in one while the other retained Fixed
  time. Chromium passed against the reset trial. Both were retired.
- `./verify full` passed including Chromium and 129 tooling tests.
  `./verify docker` passed the clean build, browser, privacy, replacement,
  persistence and recovery checks. Ticket and feature reviews, clean CI,
  operator acceptance and authorization for main remain outstanding.

Integrated 442d77d9c979a01b6549221ef5bb431ca62a9a59 into
feature/development-workflow by fast-forward from 0a11e10. Independent
Standards and Spec reviews and CodeRabbit reported zero findings.
Independent ticket CI passed both full and Docker checks. The integration
command verified the review in the destination and retired the registered
haa-workflow-15 worktree.

Ticket 15 remains claimed pending feature review, operator acceptance
of the walkthrough, separate authorization to merge into main and the
subsequent push and hosted checks.

Assembled feature beb4b8b passed full and Docker verification and
independent local CI. Both independent reviews found issues.

- Standards found that the README directed concurrent developers to
  commands with shared defaults. It now directs each worktree to
  `./dev` and links to the launcher instructions in `docs/dev.md`.
- Spec found that Git status omitted edits hidden by assume-unchanged
  and skip-worktree. In disposable repositories,
  `test_start_rejects_hidden_index_changes` failed when review accepted
  both flags. After fixing review, `test_hidden_index_changes_block_fast_forward`
  still failed because the destination advanced before rejection.
  Both passed after checking the index at review and whenever integration
  requires a clean source or destination, including before fast-forward.
- `test_ci_rejects_hidden_driver_edits` passed against the existing CI
  launcher check. CI compares its launcher with committed bytes and
  builds from the committed revision in a separate checkout.

The corrections passed `./verify full` with both Chromium widths and
132 tooling tests, then `./verify docker` with 5 lifecycle, 5 deployment
and 7 recovery tests. Fresh feature reviews and independent CI remain
pending.

Assembled feature 1477444 passed full and Docker verification, independent
local CI and both independent Standards and Spec reviews. CodeRabbit
reported five findings. Each regression failed before its correction
and passed afterward.

- The deployment privacy assertion echoed extra synthetic diagnostics.
  The deployment test now shares the lifecycle disclosure check.
- The queued CI test reached its assertions before the second process
  acknowledged contention. It now waits for that run to report the busy
  lock before exercising unrelated integration.
- A timed-out hook continued to run. The integration race fixtures now
  terminate their process groups and bound the wait before forced cleanup.
- Interrupting Docker verification killed a test suite before its cleanup
  completed. The launcher now allows 45 seconds for cleanup on Ctrl+C,
  exits unsuccessfully and skips the remaining suites.
- Switching the active Docker context redirected subsequent commands.
  Verification now retains the inspected local socket for the lifetime
  of each disposable installation, including teardown.

The corrected feature passed both Chromium widths and all 134 tooling
tests in `./verify full`. All 5 lifecycle, 6 deployment and 8 recovery
tests passed in `./verify docker`. The outer logging wrappers failed
when saving exit codes to a reserved shell variable after each run.
The final suite reports confirmed completion. Fresh feature reviews and
independent CI remain pending.

Assembled feature b3cdc43 passed independent full and Docker CI and
the Spec review. Standards found that changing Docker contexts between
volume inspection and the maintenance container starting could direct
backup or replacement to another daemon.

With a synthetic Docker CLI, both `./backup` and `./restore --replace`
used the second socket after inspection. A synthetic remote endpoint
also reached volume inspection. All four Docker connection tests passed
after sharing the local socket check between maintenance and verification.
Each command pins the validated socket while preserving Docker user
configuration. The README documents the per-command scope.

Both `./verify full` and `./verify docker` exited successfully with
both Chromium widths, 134 tooling tests, 5 lifecycle tests, 6 deployment
tests and 9 recovery tests. Fresh feature reviews and independent CI
remain pending.

Assembled feature 116bea1 passed independent full and Docker CI and
the Spec review. Standards found that Inertia read `HAA_TRIAL` directly
and shared an inherited banner during normal development.

The new development launch test failed when the HTTP response included
a synthetic inherited banner. A typed Laravel configuration section now
supplies the banner only in the trial environment. Both the development
regression and `test_identifiable_trial` passed against real local servers.

Both `./verify full` and `./verify docker` exited successfully with
both Chromium widths, 135 tooling tests, 5 lifecycle tests, 6 deployment
tests and 9 recovery tests. Fresh feature reviews and independent CI
remain pending.

Assembled feature f8ef04b passed full and Docker verification, independent
full and Docker CI, and both Standards and Spec reviews. CodeRabbit
reported two findings and an unverified concern about live edits.

Reproduced the ticket 07 timeout under a literal work[1] ancestor while
the ordinary path refreshed. Ticket 10's private directory exclusions
still worked, but Laravel's refresh plugin enabled glob matching on the
checkout path. A literal view directory check now sends reload events
through Vite's watcher. Both concurrent checkouts served changed assets.
A separate WebSocket probe confirmed full reload after editing the view
under ordinary and work[1] ancestors. The private file denial and watcher
exclusion tests passed.

A synthetic cross-origin image was blocked yet the welcome journey
passed. The journey now fails with a fixed step name, without retaining
the URL. The regression saw no connection at the second loopback origin
and no private marker in diagnostics. All eight browser tooling tests
passed.

A forced timeout in the Vite failure test left a synthetic service alive.
The test now registers launcher cleanup before waiting. Repeating the
timeout confirmed that Vite, the application and the worker all exited.
The normal failure test still checks nonzero status and the Vite error.

Both `./verify full` and `./verify docker` passed with both Chromium
widths, 136 tooling tests, 5 lifecycle tests, 6 deployment tests and
9 recovery tests. Fresh feature reviews and independent CI remain pending.

Assembled feature 32219e4 passed full and Docker verification, independent
full and Docker CI, and both Standards and Spec reviews. CodeRabbit found
that a branch retained its previous review pin indefinitely.

In a disposable repository, a new scope failed to start even after the
previous reviewed commit reached main. The regression now passes. A
changed pin requires matching start, receipt and log evidence for the
latest branch session and proof that the original target contains that
commit. CLI success alone, altered evidence and a newer unfinished review
each blocked reuse. The integrated receipt still passed review check and
the local pre-push guard. A separate test reproduced main acting as a
ticket source. Start and run now require a dedicated source branch other
than main. The project-review skill documents when reuse is possible.

Both `./verify full` and `./verify docker` passed with both Chromium
widths, 138 tooling tests, 5 lifecycle tests, 6 deployment tests and
9 recovery tests. Fresh feature reviews and independent CI remain pending.

Assembled feature 9455968b6b4baef5e8ef85bc7f5e44953dcaf2cb passed
independent full and Docker CI. Standards, Spec and CodeRabbit each
reported zero findings. The operator accepted the trial and separately
authorized the main merge. Integration and publication to main were
verified at that exact commit.

[Hosted verification](https://github.com/chrisanderberg/home-automation-analytics-web-laravel-rust/actions/runs/51517320283)
failed during `./verify full`. Eleven development tests received no URLs
and one reported Vite refusing HMR in CI. Docker was skipped.

Ticket 15 remains claimed for the standalone correction on
`fix/hosted-vite-trials` from 9455968. Verification, fresh reviews,
independent CI, separate main authorization and hosted confirmation
remain outstanding. Production deployment is separate.

After `./setup --parallel`, `CI=true ./verify full` reproduced all 12
errors. The live assets test failed with both `CI=true` and `CI=false`
and passed with CI unset. The watcher test exposed the HMR refusal.
Laravel Vite plugin 3.2.0 checks for the presence of CI. Both disposable
test launches now omit CI from their own environment copies. The real
launcher and plugin safeguards are unchanged. All 14 tests selected by
`./verify focused tooling test_dev.Development` passed with CI unset
and with `CI=true`.

The corrected `CI=true ./verify full` passed, including 138 tooling
tests. `./verify docker` passed lifecycle, deployment and recovery
checks. Independent CI and review of the committed correction, separate
authorization for main and a successful hosted run are still pending.
