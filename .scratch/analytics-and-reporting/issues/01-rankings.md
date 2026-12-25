# 01: Calculate and display single-variant rankings

**What to build:** Let an operator open Rankings for a control and see every active model–condition pair scored from accumulated evidence for one variant.

Blocked by: None (can start immediately)

Status: claimed

Branch: t3/implement-rankings

Base: feature/analytics-and-reporting at 9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041

[Analytics and reporting](../spec.md)

User stories: 2, 3, 5, 6, 11, 12, 13, 14, 15

- [ ] Open on the alphabetically first active variant. Switching the dropdown recomputes the matrix. Explain when no active variant exists.
- [ ] Calculate in Rust from one consistent read. Divide transitions to unacceptable by acceptable time and transitions to acceptable by unacceptable time. Score by recovery rate divided by the sum of the two rates. Keep overlapping conditions separate.
- [ ] Distinguish No evidence (all zeros) from Insufficient evidence. Explain missing positive durations and absent transitions. With both durations positive, flag one-direction estimates of 0% or 100% and apply no other threshold.
- [ ] Show two-decimal percentages and global ranks across the entire matrix. Count strictly higher exact scores plus one, leaving unrankable cells visible without ranks.
- [ ] Verify through HTTP/Inertia and Chromium with synthetic totals, including 900 ms acceptable, 100 ms unacceptable, three failures and one recovery yielding 75%. Cover exact ties (1, 2, 2, 4), identical rounded displays with different ranks, and large totals without overflow.
