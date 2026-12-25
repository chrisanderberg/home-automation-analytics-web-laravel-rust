# 08: Explain comparison exclusions and calculations

**What to build:** Let an operator account for every selected pair and inspect the evidence on either side of a comparison.

Blocked by: 04, 07

Status: claimed

Branch: `t3/comparison-details` from `feature/analytics-and-reporting` at `4ecdd45005ee4999ccba3e5db8ac0f04042682b4`.

[Analytics and reporting](../spec.md)

User stories: 31, 32, 33

- [ ] Show selected, compared and excluded counts. List each exclusion once in a visible expandable section even when no pairs qualify.
- [ ] Keep any available score, state reasons for each affected variant and omit shared ranks and movement for excluded pairs.
- [ ] Offer details from the displayed evidence on both sides using shared ranks and the shared eligible population where applicable.
- [ ] Verify counts, both-side and one-side failures, swapped explanations, empty intersections and accessible disclosure through HTTP and Chromium.
