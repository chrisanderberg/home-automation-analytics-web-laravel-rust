# 04: Inspect scores and evidence limitations

**What to build:** Let an operator open a result and understand its estimate or why it cannot be calculated.

Blocked by: 01

Status: claimed

Branch: t3/score-details

Base: feature/analytics-and-reporting at 3fa8b89788a4961ee5ba9f10aa63d0fc3e558047

[Analytics and reporting](../spec.md)

User stories: 8, 9, 10, 11, 12, 13, 15, 18

- [ ] Show exact holding durations and directional counts, failure and recovery rates with units, observed and stationary acceptability, rank and eligible population size where defined.
- [ ] Calculate observed acceptability from acceptable time over total time when positive. Explain unavailable values and one-direction limitations. Offer extra precision for scores that look tied.
- [ ] Use the displayed report’s evidence even when a contribution arrives during inspection.
- [ ] Verify HTTP and keyboard and touch journeys for 90% observed versus 75% stationary, partial contributions, undefined measures and both one-direction outcomes.
