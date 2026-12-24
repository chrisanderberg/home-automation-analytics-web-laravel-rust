# 03: Agent routing and local metrics

**What to build:** Assign appropriate reasoning effort and compare workflow performance privately across worktrees.

Blocked by: None

Status: claimed

- [ ] Provide actionable project instructions for Astra effort selection, escalation, handoffs, independent reviewers and concurrency limits.
- [ ] Record and summarize per-assignment metrics from the specification through a local command, preserving missing values and privacy across linked checkouts.
- [ ] Test synthetic recording, summaries and privacy. Document secure GitHub CLI setup using the system keyring.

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
