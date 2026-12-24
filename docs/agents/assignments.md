# Assignments in this repository

## Dispatch

The coordinator selects Astra and sets effort explicitly for each assignment.
Keep upstream skills and global settings unchanged. If the requested model or
effort is unavailable, report the limitation and record only confirmed settings.

| Effort | Work |
| --- | --- |
| Medium | Coordination, planning, assembled feature and standalone main reviews, complex or high-risk work in any role |
| Low | Established CRUD patterns, simple Inertia pages, straightforward tests and docs, routine independent ticket reviews and merges |

Use Medium from the start for unfamiliar framework APIs, architecture,
complex debugging, review disputes, process concurrency, security, privacy,
SQLite integrity, statistical or ranking logic and final reviews.

Claim independent unblocked tickets in separate worktrees. Run at most three
implementers concurrently. For each candidate start Standards and Spec in
parallel in separate fresh contexts with the same pinned scope and evidence.
Keep their assessments independent. Follow the [review and integration
gates](../../.scratch/development-workflow/spec.md#review-and-integration)
before merging. Metrics confer no approval.

## Escalate from Low to Medium

This handoff applies only to Low assignments. Stop after two unsuccessful
fixes for the same problem. An expected red test in TDD does not count as
a failed fix. Stop immediately for
architecture or behavior questions, unexpected boundaries, contradictions
with installed framework docs, or sensitive risks such as privacy, security,
compatibility, data integrity or costs. A Low reviewer who finds a
behavioral or architectural problem hands off immediately too.

Preserve the worktree and report to the coordinator. Hand over the ticket,
branch, base, HEAD, uncommitted progress, failed approaches, focused test
commands and outcomes, relevant decisions and open question. Use sanitized
evidence. End the segment and release ownership. On either trigger the
coordinator automatically starts a fresh Astra Medium agent with the handoff
to resume in that checkout. Medium agents take unresolved blockers to the
coordinator. Refer unresolved decisions and scope changes to the operator.
Continue independent work.

## Measure each assignment

At dispatch note the start time and available usage counters. At completion
or handoff, the coordinator records one non-overlapping segment per agent
from the checkout containing the tracked feature or ticket. Use a measured
elapsed duration including waits and assignment-specific token counts or
counter deltas. Never scrape transcripts. Use only structured metadata.
Replace the synthetic values below with observations.

```sh
./metrics record <<'JSON'
{"assignment":"workflow-efficiency/03","role":"implementer","model":"gpt-6.3-astra","effort":"low","elapsed_ms":91000,"verification_ms":8000,"input_tokens":1200,"output_tokens":400,"escalations":0}
JSON
./metrics summary
./metrics summary --by-role
```

- Require the feature slug or `feature/NN` and a role of `coordinator`,
  `planner`, `implementer`, `standards`, `spec` or `integrator`. Use
  `astra` when only the family is known. Effort is `low` or `medium`.
- Additional nonnegative integer fields are `cached_input_tokens`,
  `reasoning_tokens`, `total_tokens`, `review_rounds`, `findings` and
  `quota_wait_ms`. Count escalations on the outgoing segment. Attribute
  each shared verification or quota wait once to its owner.
- Omit unknown fields or use JSON null. Reserve zero for measured zero.
  Summaries group by assignment, role, model and effort. `--by-role`
  combines assignments. Check each measure's `observed` against `segments`
  before comparing totals. All-missing totals stay null. Parallel durations
  overlap and token categories can overlap. Token counts cannot establish quality.

Keep the owner-only `assignment-metrics.jsonl` in the common Git directory
local to this clone and its linked worktrees. The command uses its own
checkout for the tracker and storage, even when invoked from elsewhere
with Git environment overrides. Keep records and summaries out
of commits, review submissions and external reports. After an interrupted
write, recording separates the next segment from the unfinished line.
If any records are invalid, summaries print totals for valid records only,
report the skipped count on stderr and exit nonzero. Treat those totals
as incomplete.

## GitHub CLI access

The operator unlocks the system keyring in the local session used by agents.
With token environment overrides unset and GitHub CLI configuration outside
the checkout, run [`gh auth login --hostname github.com --web`](https://cli.github.com/manual/gh_auth_login)
once in a private terminal. Complete browser authorization there. Inspect
[`gh auth status --hostname github.com`](https://cli.github.com/manual/gh_auth_status)
privately and confirm the active account uses the keyring. Keep device codes,
tokens and command output out of chat, files in the project and reviews.

GitHub CLI can fall back to plaintext if the store fails. If it reports file
storage, stop, log out the affected account, revoke that authorization on
GitHub, repair keyring access and repeat. Never use insecure storage or
display the token. Authentication grants no publication or deployment approval.

If HTTPS Git needs a credential helper, the operator can run
[`gh auth setup-git --hostname github.com`](https://cli.github.com/manual/gh_auth_setup-git).
Only when authorized publication changes workflow files and the OAuth scope
is missing, the operator can add it with
[`gh auth refresh --hostname github.com --scopes workflow`](https://cli.github.com/manual/gh_auth_refresh).
Recheck keyring storage after refreshing.
