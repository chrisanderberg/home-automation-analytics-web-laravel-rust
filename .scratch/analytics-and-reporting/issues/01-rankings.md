# 01: Calculate and display single-variant rankings

**What to build:** Let an operator open Rankings for a control and see every active model–condition pair scored from accumulated evidence for one variant.

Blocked by: None (can start immediately)

Status: resolved

Branch: t3/implement-rankings

Base: feature/analytics-and-reporting at 9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041

[Analytics and reporting](../spec.md)

User stories: 2, 3, 5, 6, 11, 12, 13, 14, 15

- [x] Open on the alphabetically first active variant. Switching the dropdown recomputes the matrix. Explain when no active variant exists.
- [x] Calculate in Rust from one consistent read. Divide transitions to unacceptable by acceptable time and transitions to acceptable by unacceptable time. Score by recovery rate divided by the sum of the two rates. Keep overlapping conditions separate.
- [x] Distinguish No evidence (all zeros) from Insufficient evidence. Explain missing positive durations and absent transitions. With both durations positive, flag one-direction estimates of 0% or 100% and apply no other threshold.
- [x] Show two-decimal percentages and global ranks across the entire matrix. Count strictly higher exact scores plus one, leaving unrankable cells visible without ranks.
- [x] Verify through HTTP/Inertia and Chromium with synthetic totals, including 900 ms acceptable, 100 ms unacceptable, three failures and one recovery yielding 75%. Cover exact ties (1, 2, 2, 4), identical rounded displays with different ranks, and large totals without overflow.

## Implementation and verification

Rankings reads the control, active definitions and selected totals together in a SQLite transaction. Rust forms the matrix after the read, compares exact fractions by cross multiplication and rounds only the displayed percentage. Products can exceed 128 bits, so the calculation uses the existing locked num-bigint 0.4 dependency directly. Only the selected variant identifier is sent in the query.

- HTTP/Inertia red then green. The missing report returned 404. Subsequent tests exposed uniform ranks, absent exclusion reasons and an ignored variant selection. All four focused tests passed, including the 75.00% example, competition ranks, near ties at maximum totals, incomplete evidence, one-direction flags and no active variant.
- Chromium red then green. The control initially lacked Rankings navigation. Desktop keyboard and mobile touch journeys now open Rankings, verify empty pairs, switch to Strict and check the resulting score and rank.
- Parallel setup and full verification passed. The feature tip was already merged at the recorded base. Full verification covered formatting, Clippy, 89 Rust tests, TypeScript, frontend checks and build, both Chromium sizes and 185 tooling tests.
- Independent reviews, CI and integration remain with the coordinator.

### CodeRabbit follow-up on 16e2c7d

Chromium reproduced the missing explanation for an unavailable selection.
Rankings now explains the problem and prompts for an active variant. Both
Chromium sizes passed after the fix, including choosing Default and seeing
the warning clear. All four focused Rust tests passed. HTTP/Inertia verifies
that archiving the selected variant leaves the remaining option available
without substituting it or showing its rows.

### Integration

Independent CI passed full and Docker checks for 0d931813a23cee70250f3624e5333f9682534c65
against c1772437d1c82e728089d60d73d902bf81c5c54a. Standards, Spec and
CodeRabbit finished with zero findings. The coordinator checked the
one-direction transition concern against Fixed time / Weekday and the HTTP
tests. A fresh review passed unchanged.

The review receipt passed before and after the feature fast-forward.
The saved CI receipt still matches the original target tip. Running CI
check against the advanced target reports a mismatch as expected.
