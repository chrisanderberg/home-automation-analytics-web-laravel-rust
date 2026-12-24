# Workflow efficiency

Status: ready-for-agent

## Problem Statement

I want reliable hosted checks and fewer delays from exhausted CLI reviews. I need evidence about the cost of implementation, verification and review before changing any gate.

## Solution

Use the hosted CI flag in disposable checks, schedule included reviews around available capacity and choose reasoning effort by assignment. Keep performance data private and local. Preserve the [approved workflow](../development-workflow/spec.md).

## User Stories

1. As a developer, I want a CI-only failure to surface before publication.
2. As an operator, I want stage durations so I can identify redundant work.
3. As a coordinator, I want to see included CLI capacity before submitting a candidate.
4. As a coordinator, I want blockers prioritized and capacity reserved for final review when appropriate.
5. As an implementer, I want independent work to continue while a review waits.
6. As an operator, I want exhausted or unknown quota to leave approval pending without purchases.
7. As a coordinator, I want routine assignments to use Low and sensitive ones to use Medium.
8. As an implementer, I want failed attempts and evidence handed over on escalation.
9. As a reviewer, I want independent fresh contexts and Medium effort on the assembled feature.
10. As an operator, I want assignment summaries without exposing source, conversations, household data or credentials.
11. As a maintainer, I want to authenticate once using the system keyring.

## Implementation Decisions

- Preserve the existing TDD, independent review, CodeRabbit, verification, integration, acceptance and publication gates. Keep three concurrent implementers maximum. Keep upstream skills unchanged.
- Set CI=true for isolated setup and verification. Measure setup, full and applicable Docker stages without changing receipt identity. Measure before considering reductions.
- Use a coordinator-owned queue. Consult machine-readable CodeRabbit usage before submission. Prefer work that unblocks others and reserve the last available slot for an impending feature review without starving its prerequisites. Recheck capacity when resuming. Never enable paid credits. A scheduling decision confers no review approval.
- Use Astra Medium for coordination, planning, complex or high-risk work and assembled reviews. Use Low for routine implementation, routine independent ticket reviews and routine merges. Escalate after two unsuccessful attempts at the same problem or immediately on architectural or behavioral issues, unexpected boundaries, framework contradictions or sensitive risks. Hand off existing evidence and progress.
- Provide local structured metrics for assignment, role, model, effort, elapsed time, available token counts, verification duration, review rounds and findings, escalations and quota wait. Preserve unknown values. Keep metrics outside version control, shared across linked worktrees. Exclude raw logs, secrets, personal data, free-form prompts and payloads. Document secure GitHub CLI access without storing credentials in the project.

## Testing Decisions

Use disposable Git fixtures and observable outcomes at the three operator-approved command boundaries. Test isolated CI environment and timing, scheduling with simulated quota responses and local assignment recording and summaries with synthetic data. Exercise failure paths and privacy. Live reviews remain separate from automated tests.

## Out of Scope

No reduction in verification, changes to application behavior, paid credits, global skill edits, automatic publication, or deployment. No transcript scraping or inference of model quality from token totals.

## Further Notes

The [CI](issues/01-ci.md), [review scheduling](issues/02-scheduling.md) and [agent routing](issues/03-assignments.md) tickets can start independently. Authentication on this machine is a separate operator-assisted step.
