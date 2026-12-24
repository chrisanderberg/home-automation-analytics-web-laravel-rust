# 03: Agent routing and local metrics

**What to build:** Assign appropriate reasoning effort and compare workflow performance privately across worktrees.

Blocked by: None

Status: resolved

- [x] Provide actionable project instructions for Astra effort selection, escalation, handoffs, independent reviewers and concurrency limits.
- [x] Record and summarize per-assignment metrics from the specification through a local command, preserving missing values and privacy across linked checkouts.
- [x] Test synthetic recording, summaries and privacy. Document secure GitHub CLI setup using the system keyring.

## Comments

- Claimed on `efficiency/03`. Test the agreed local command boundary with synthetic Git fixtures.

- Added project-only Astra routing and fresh handoff instructions, keyring
  guidance and a local JSON command for tracked assignments. The coordinator
  supplies observed durations and counts. Unknown values remain distinct
  from zero. Linked worktrees share an owner-only, locked file in Git metadata.
- Setup and agent registration passed. Red checks showed a missing command,
  acceptance of unvalidated metadata and missing tracker support. Green
  `python3 -B -m unittest discover tests/tooling -p test_metrics.py` passed
  five synthetic tests including linked writers and cross-assignment totals.
  Full verification, independent reviews, CodeRabbit and integration pending.
  No authentication changes made.
- Merged target `9e07372` while retaining starting commit `755e22c`.
  Clarified automatic Low-to-Medium handoff for reviewers and implementers.
  `./verify full` passed including desktop and mobile Chromium and 151 tooling
  tests. Independent reviews, CodeRabbit, isolated CI and integration pending.
- Isolated CI passed on `34c974b`. CodeRabbit found an ambiguous scheduler
  test and questioned whether the CLI reports a positive wait with usable
  capacity. Each synthetic rejection now changes a single field. Complete
  partially used responses pass with absent or zero delay, including the
  observed CLI shape. CLI help and published release notes did not establish
  positive delay as usable. Ambiguous, partial and warning responses still
  leave review pending. No changes to submission or billing behavior.
  Disposable mutations removing the state guard or rejecting zero delay
  failed the new tests. Focused tests and full verification passed with
  the original scheduler. Fresh reviews and isolated CI pending.
- Integrated `b9d9a379d6ec1af1a8d31647d8157d093247998d` into
  `feature/workflow-efficiency`. Full verification and independent CI
  passed. Docker was inapplicable. Final Standards, Spec and CodeRabbit
  reviews reported zero findings. The post-integration check passed and
  the registered source worktree was retired.
- CodeRabbit reported six findings across the assembled feature at
  `93908b2`. Metrics now use only the shared synthetic Git setup.
  Missing model and effort remain separate in role summaries. An interrupted
  append previously blocked all summaries in a failing CLI test. Valid
  records now survive on both sides of a damaged line, with a nonzero exit
  and skipped count. Full verification and all three Docker suites passed.
  Fresh assembled reviews and isolated CI pending.
- Full, Docker, isolated CI and independent Standards and Spec checks
  passed at `f19f16d`. CodeRabbit reported two findings. A synthetic
  second clone reproduced redirected metrics. Both Git calls now use the
  command checkout with inherited Git overrides removed. Linked worktrees
  retain common storage. Full verification and all Docker suites passed
  after both corrections. Fresh reviews and isolated CI pending.
