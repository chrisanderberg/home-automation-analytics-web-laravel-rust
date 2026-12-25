# 07: Compare variants over a shared population

**What to build:** Let an operator compare two standards on equal terms and reverse the direction of the question.

Blocked by: 01

Status: claimed

Branch: `t3/compare-analytics-reports` from `feature/analytics-and-reporting` at `3fa8b89788a4961ee5ba9f10aa63d0fc3e558047`.

[Analytics and reporting](../spec.md)

User stories: 25, 26, 27, 28, 29, 30

- [ ] Default to the first two active variants alphabetically. Offer distinct Baseline and Alternative dropdowns, explicit archived choices and guidance when options are scarce. Never auto-select an archive.
- [ ] Read both sides consistently. Recalculate competition ranks on the intersection of rankable pairs, independently for each variant. Do not reuse ranks calculated over a larger population.
- [ ] Show a sortable table of model, condition, scores, shared ranks, alternative minus baseline in percentage points from unrounded scores and baseline minus alternative rank. Label climbs, falls and unchanged positions.
- [ ] Swap preserves the population and reverses signed changes. Handle an empty intersection without inventing ranks.
- [ ] Verify HTTP and browser results for a missing baseline leader on the alternative side, genuine ties, a score increase with a rank fall, identical variant prevention and Swap.
