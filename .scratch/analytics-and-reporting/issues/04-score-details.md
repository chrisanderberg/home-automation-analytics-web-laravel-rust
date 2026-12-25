# 04: Inspect scores and evidence limitations

**What to build:** Let an operator open a result and understand its estimate or why it cannot be calculated.

Blocked by: 01

Status: resolved

Branch: t3/score-details

Base: feature/analytics-and-reporting at 3fa8b89788a4961ee5ba9f10aa63d0fc3e558047

[Analytics and reporting](../spec.md)

User stories: 8, 9, 10, 11, 12, 13, 15, 18

- [x] Show exact holding durations and directional counts, failure and recovery rates with units, observed and stationary acceptability, rank and eligible population size where defined.
- [x] Calculate observed acceptability from acceptable time over total time when positive. Explain unavailable values and one-direction limitations. Offer extra precision for scores that look tied.
- [x] Use the displayed report’s evidence even when a contribution arrives during inspection.
- [x] Verify HTTP and keyboard and touch journeys for 90% observed versus 75% stationary, partial contributions, undefined measures and both one-direction outcomes.

## Implementation and verification

Each Rankings cell opens a keyboard and touch dialog from the displayed report. Rust supplies integer totals as strings, per-second rates rounded to six places, observed acceptability and an eight-place stationary percentage with its exact fraction. Positive rates too small to round visibly are marked below 0.000001 per second. The eligible count comes from ranked cells in the displayed matrix.

- HTTP/Inertia red then green. Missing details, missing partial results and missing precision failed in turn. All four focused Rankings tests passed, including the 90% observed and 75% stationary example, undefined measures, both one-direction outcomes and maximum totals.
- Chromium first failed at partial inspection. Desktop keyboard and mobile touch passed after adding the dialog, including additional contributions after report generation and both one-direction limitations.
- Parallel setup and full verification passed, including formatting, Clippy, 89 Rust tests, TypeScript, frontend checks and build, both Chromium sizes and 187 tooling tests. The feature tip was already merged at the recorded base.
- Independent CI passed full and Docker checks for cf45c0a2b197c38a8d0a961e3602475685881f65 against 749500d8d976d9fed27085ed73e566ba74cfd93e. Standards, Spec and CodeRabbit reported zero findings. The review receipt passed before and after the feature fast-forward.
