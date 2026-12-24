# 15: Interactive landing page and complete workflow rehearsal

**What to build:** Let the operator explore how a different definition of success changes a synthetic lighting decision.

Blocked by: 06, 12, 13, 14

Status: claimed

- [x] Replace the welcome page with the application name, purpose and one meaningful React and Inertia interaction. Clearly identify synthetic trials.
- [ ] Demonstrate red and green tests, responsive keyboard interaction, isolated trials, Docker persistence, both review levels and clean CI.
- [ ] Present a resettable walkthrough. Reverify feedback changes and record operator acceptance separately from authorization to merge.
- [ ] After authorization, integrate, push main, monitor hosted checks and record the result. Keep production deployment separate.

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
