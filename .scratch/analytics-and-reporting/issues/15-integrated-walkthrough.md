# 15: Replace the synthetic demonstration with the complete analytics walkthrough

**What to build:** Let the operator evaluate rankings, comparison and export together in one repeatable trial driven by actual synthetic evidence.

Blocked by: 03, 08, 09, 10, 12, 13, 14

Status: claimed

Branch: `t3/integrated-analytics-walkthrough` from `feature/analytics-and-reporting` at `5ec5bc31819416e354d2402dd1a8cd320d0ca72c`.

[Analytics and reporting](../spec.md)

User stories: 1, 21, 24, 36, 37, 43, 45

- [ ] Retire the hardcoded comparison page and links. Update affected launcher behavior, documentation and verification together. Preserve unrelated experiment and evidence trial journeys.
- [ ] Document and exercise the analytics scenario through the real reports. Inspect scores, switch variants to reverse the leader, rerank a filtered population, include archives and inspect exclusions.
- [ ] Carry selections into Compare, check summaries, swap variants and reconcile the chart with the table. Download the full CSV while filtered and verify the authenticated export at unchanged state.
- [ ] Submit evidence, confirm a stable open report, refresh to observe the change, then stop, reset and restart to recover the original results.
- [ ] Verify desktop and mobile journeys, trial isolation, clean installation, Docker replacement with persistent evidence and private diagnostics. Use synthetic data throughout.
- [ ] Provide one combined walkthrough for operator acceptance after feature verification and review. Leave main merge and deployment for separate authorization.
