# 08: Explain comparison exclusions and calculations

**What to build:** Let an operator account for every selected pair and inspect the evidence on either side of a comparison.

Blocked by: 04, 07

Status: resolved

Branch: `t3/comparison-details` from `feature/analytics-and-reporting` at `4ecdd45005ee4999ccba3e5db8ac0f04042682b4`.

[Analytics and reporting](../spec.md)

User stories: 31, 32, 33

- [x] Show selected, compared and excluded counts. List each exclusion once in a visible expandable section even when no pairs qualify.
- [x] Keep any available score, state reasons for each affected variant and omit shared ranks and movement for excluded pairs.
- [x] Offer details from the displayed evidence on both sides using shared ranks and the shared eligible population where applicable.
- [x] Verify counts, both-side and one-side failures, swapped explanations, empty intersections and accessible disclosure through HTTP and Chromium.

## Implementation and verification

Implementation commit `268bb0d5bef7357e678bae8d987c602304257c06` retains excluded cells from the same read as compared cells. Only the shared pairs receive ranks and movement. Both sides reuse score inspection. The exclusion list opens automatically when no pair qualifies.

- HTTP/Inertia failed on the missing exclusions prop, then passed with available scores, absent ranks and movement, reversed sides, multiple reasons and an empty intersection.
- Chromium first failed at disclosure and then at inspection. Desktop keyboard and mobile touch journeys passed with six selected, four compared and two excluded, and again with all six excluded. Inspection showed ranks 1 and 3 of 4 and kept a valid excluded score unranked. Existing pending selection, Swap and failure recovery checks passed.
- `./setup --parallel` passed. The latest feature branch was already merged at the original base.
- `./verify full` passed from 20:58:56 to 21:03:53 UTC on 2026-12-25. Formatting, Clippy, 95 Rust tests, TypeScript, frontend checks, production build, Chromium at 1280×800 and 375×812 and 187 tooling tests passed.

## Integration

Independent CI passed full and Docker checks for
`80e430cc738d545ec9e2015d2456b0645fc8ea3c` against the original base.
After the shared result types moved, Standards, Spec and CodeRabbit each
reported zero findings. The review receipt passed before and after the
fast-forward to feature/analytics-and-reporting.
