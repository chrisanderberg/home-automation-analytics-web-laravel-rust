# 09: Summarize ranking changes

**What to build:** Let an operator see which pairs moved most and whether the leading group changed.

Blocked by: 07

Status: resolved

Branch: `t3/movement-summary` from `feature/analytics-and-reporting` at `749500d8d976d9fed27085ed73e566ba74cfd93e`.

[Analytics and reporting](../spec.md)

User stories: 34, 35

- [x] Count climbs, falls and unchanged shared ranks. Identify every pair tied for largest climb or fall and handle absent directions explicitly.
- [x] Compare the full sets of rank-one pairs by identity. Omit statistical superiority claims, excluded pairs and fictitious leaders when none qualify.
- [x] Verify through HTTP and Chromium with tied leaders, a changed tie membership, unchanged ranks, Swap and an empty intersection.

## Implementation and verification

Implementation `0814fcc` summarizes shared ranks. Each row represents the same model and condition on both sides, so a change in rank-one membership on any row means the leading set changed.

- HTTP/Inertia first failed on the missing summary. Focused tests passed for an excluded leader, movement counts and extremes, Swap, a two-way tie with one member replaced, identical ranks with different scores and an empty intersection.
- Chromium first failed to find the movement summary. Desktop and mobile then passed for tied largest movements in both directions, absent directions, changed and unchanged leaders, Swap and hidden summaries during pending and empty comparisons.
- `./setup --parallel` passed. Merging `feature/analytics-and-reporting` reported already up to date at the original base.
- `./verify full` passed in 374.00 seconds with formatting, Clippy, 94 Rust tests, frontend checks and build, Chromium at 1280×800 and 375×812, and 187 tooling tests.

## Feature sync

Merged `3754a68` into the ticket branch at `50c655c`, preserving the original base.
The HTTP test first failed on snake_case summary fields and passed after aligning
them with the camelCase result details. Chromium checked the same summary in
the table and slope chart, including reversed movement after Swap, exclusions,
pending selections, empty comparisons and changes in tied leaders.

`./verify full` passed in 300.643 seconds with 97 Rust tests, frontend checks
and build, desktop and mobile Chromium, and 187 tooling tests.

## Integration

Independent CI passed full and Docker checks for
`6d8ebb576303b7bbc253362ac7b871f64db1fcd0` against
`3754a68abdb381a893829837e0748b318b2af196`. Standards, Spec and
CodeRabbit each reported zero findings. The review receipt passed
before and after the fast-forward to feature/analytics-and-reporting.
