# 07: Compare variants over a shared population

**What to build:** Let an operator compare two standards on equal terms and reverse the direction of the question.

Blocked by: 01

Status: resolved

Branch: `t3/compare-analytics-reports` from `feature/analytics-and-reporting` at `3fa8b89788a4961ee5ba9f10aa63d0fc3e558047`.

[Analytics and reporting](../spec.md)

User stories: 25, 26, 27, 28, 29, 30

- [x] Default to the first two active variants alphabetically. Offer distinct Baseline and Alternative dropdowns, explicit archived choices and guidance when options are scarce. Never auto-select an archive.
- [x] Read both sides consistently. Recalculate competition ranks on the intersection of rankable pairs, independently for each variant. Do not reuse ranks calculated over a larger population.
- [x] Show a sortable table of model, condition, scores, shared ranks, alternative minus baseline in percentage points from unrounded scores and baseline minus alternative rank. Label climbs, falls and unchanged positions.
- [x] Swap preserves the population and reverses signed changes. Handle an empty intersection without inventing ranks.
- [x] Verify HTTP and browser results for a missing baseline leader on the alternative side, genuine ties, a score increase with a rank fall, identical variant prevention and Swap.

## Implementation and verification

Implementation commit `08ffbdbd6d951f5e41bab3ca79d284e7af50b38f` reads both variants and the active population in one transaction. Compare uses the Rankings estimator and competition ranking on the intersection. Exact fractions are subtracted before rounding the percentage-point change.

- HTTP/Inertia first returned 404, then an empty table for qualifying pairs. Both tests passed after implementation. A missing baseline leader leaves ranks 1, 2, 2, 4. A rise from 60.004% to 70.006% displays +10.00 pp and a fall of two positions. Swap reverses both changes.
- Chromium first failed to find Compare. Desktop keyboard and mobile touch journeys passed for shortages, no shared results, distinct choices, shared ties, sorting, Swap and explicitly selecting an archived alternative.
- Parallel setup passed. Merging the feature branch reported already up to date at the original base.
- `./verify full` passed with formatting, Clippy, 91 Rust tests, TypeScript, frontend checks and build, Chromium at 1280×800 and 375×812, and 187 tooling tests.

## Follow-up on overlapping selections

- Reproduced the CodeRabbit finding in synthetic Chromium with network latency. Selecting Wide as Baseline and then Zero as Alternative before the first response lost Wide on the settled page.
- Both dropdowns, their disabled choices and Swap now follow the latest pending pair. A loading message replaces the previous results. Finishing a superseded visit cannot clear a newer choice. Settled server props supply the displayed pair again after completion, history navigation or a failed request.
- The browser journey checks the final pair, hidden stale rows, distinct choices, Back, Swap during a pending change and recovery after a network failure.
- `./verify full` passed in 249.98 seconds with 94 Rust tests, formatting, Clippy, frontend checks and build, Chromium at 1280×800 and 375×812, and 187 tooling tests. The branch includes feature commit `f07769e` and retains the original `3fa8b89` base.

## Integration

Independent CI passed full and Docker checks for
`c438f9d65b2d3a462d26c3df26fa4722af15182b` against
`f07769e7263587dfd1bca618123db4fe866f9d68`. After the helper ordering
and overlapping selection fixes, Standards, Spec and CodeRabbit each
reported zero findings. The review receipt passed before and after
the fast-forward to feature/analytics-and-reporting.
