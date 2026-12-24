---
name: project-review
description: Review a committed ticket, standalone change or assembled feature before integration using independent code-review agents and CodeRabbit.
---

# Project review

Work locally from a clean worktree root on a dedicated branch. Run full
verification first. Identify the original starting SHA from the tracker,
the destination branch and the approved spec and ticket. Use one branch
per active scope. Start and run reviews from a source branch other than
main. Keep the original base even after merging an advancing target.

Reuse a branch name for new work only after its latest reviewed commit
has reached the original target. On a change of scope or base, start
checks that target's ancestry and the latest session's saved start,
receipt and CLI log. A clean review alone leaves the pin active. A newer
unfinished review blocks reuse even if an older one was integrated.
Keep the shared evidence for subsequent checks and publication.

1. Run `./review start` with the scope below. Save the printed base,
   candidate SHA and instruction list. Inspect the entire committed range
   and context locally for privacy before sharing with any reviewer.
   Stop for secrets, databases, household information, request logs or
   payloads. Filename checks alone cannot establish safety.
2. Load the installed upstream `code-review` skill unchanged. Apply all
   its steps with the printed base and explicit spec and ticket paths.
   Start Standards and Spec reviewers concurrently in fresh independent
   contexts. Give each the worktree, exact commits and relevant pinned
   guidance. Include every ticket for an assembled feature. Require both
   reports and explicit zero findings on each axis. Treat any reviewer
   warning as a blocking result. Keep raw
   reports private outside version control.
3. Only after those passes, attest to both by supplying the exact full
   candidate SHA twice. Pass `--synthetic` to confirm the complete range
   and instructions are safe. These are coordinator attestations. The
   command does not launch agents or verify their identities.
4. Run `./review check` with the same scope before integration and again
   after fast-forward. Summarize results in the tracker on a subsequent
   revision. Keep the reviewed commit unchanged.

Example for a ticket, with BASE set to the original commit and SHA to
the candidate printed by start

```sh
set -- --base "$BASE" --target feature/development-workflow --scope ticket \
    --spec .scratch/development-workflow/spec.md \
    --ticket .scratch/development-workflow/issues/10-review.md
./review start "$@"
# Inspect privacy and obtain both independent passes here.
./review run --standards-pass "$SHA" --spec-pass "$SHA" --synthetic
./review check "$@"
```

## Coordinate included reviews

One coordinator keeps the ready queue across worktrees. After both
independent passes, use local source branch names in arrival order.
For example, with one remaining prerequisite for a feature

```sh
set -- --reserve-final --queue ready:docs blocker:api required:last-ticket
./review schedule "$@"
# From the selected branch's worktree with its own attestations
./review run --standards-pass "$SHA" --spec-pass "$SHA" --synthetic "$@"
```

Priority is `required` (prerequisites of the impending feature), `blocker`
(unblocks other work), `final` (assembled feature), then `ready`. Ties go
to the oldest entry. Use `--reserve-final` only as assembly approaches.
The last slot then goes only to a prerequisite or the assembled feature.
Remove the reservation if assembly slips. Refresh the queue after each
attempt, removing completed or stale entries. Omit queue flags on `run`
only for a single candidate without a reservation.

Before rerunning a review, use `./review schedule` with the queue to check
capacity. This advisory command preserves existing approval, grants no new
approval and books no remote slot. Usage must match the checkout's single
GitHub origin (HTTPS or SSH). A partial report leaves submission pending
even if included reviews appear available and only the credit lookup
failed. Wait for a complete report before submitting.

Supply the same queue to `run`. Once a new attempt starts, it revokes
the previous receipt before checking usage again. An incomplete report
at this point leaves approval pending. Submissions are serialized across
linked worktrees. Keep other clones under the same coordinator. If busy,
reserved, exhausted or uncertain, leave review pending, record the
wait locally and continue unrelated work. Recheck with `schedule` when
capacity or readiness changes. Resume with `run` only for unchanged
pins and passes. After interruption confirm the CLI has stopped before
retrying. Never enable credits or retain raw usage responses.

## Integration and publication

For main use `--target main --scope feature` and omit `--ticket`, or use
`--target main --scope standalone` with one ticket and all feature checks.
Run `./review install` once per clone. Existing custom hooks require manual
composition. Obtain explicit operator authorization for every main merge.
A receipt grants no publication authority.

After authorized integration and verification, set `published` to the full
commit SHA verified for publication. From the clean main checkout, run
`git push origin "${published}:refs/heads/main"`. The guard requires the
source SHA to match the reviewed local main HEAD. It allows remote main
creation or an update from the reviewed target tip. Branch names, HEAD
and abbreviated SHAs are rejected as sources. If main advances, stop
and recheck the candidate and authorization before publication.

Any finding at any severity blocks approval. Check disputed findings
against the spec and tests, escalate persistent disputes to the operator
and never waive them. After corrections or target changes, commit,
verify and repeat from step 1. Starting again invalidates that approval.
Warnings, incomplete results, connectivity failures and exhausted quota
leave review pending. Never enable paid credits. Inspect private output
under the Git common directory in haa-reviews before retrying. Receipts
and logs are local consistency checks within a trusted clone.
