# 16: Make ranks and movement easy to scan

Status: resolved

Blocked by: 15

Branch: `t3/rank-encoding-feedback` from `feature/analytics-and-reporting` at `6a9f0bf5b0311bb9defcdd2e41f8becba518b50d`.

[Analytics and reporting](../spec.md) · Operator feedback on stories 6, 14, 28, 29, 34 and 36

- Color numeric ranks by tie midpoint in both Rankings views and independently on both Compare sides, including slope endpoints. Explain the scale.
- Show colored arrows with absolute counts and accessible movement text throughout Compare.
- Preserve the current layout and record Rust as the authority for product decisions.
- Verify rendered colors, ties, exclusions, filters, sorting, swaps and accessible names with synthetic desktop and mobile Chromium journeys. Update the walkthrough.

## Implementation and verification

The existing Rust competition ranks drive the scale. Rankings counts eligible
pairs across the selected cells. Compare counts each side’s ties separately
over the shared population. The chart and table use the same colors and
movement labels. Summary arrows count pairs, while row arrows count places.

Chromium initially failed on the single eligible list result, then on the
shared-rank colors and finally on the old signed movement label. The journeys
inspect computed badge backgrounds, SVG fills, arrow text, colors and
accessible names using disposable synthetic data. See the updated
[walkthrough](../../../docs/trial.md#analytics-walkthrough).

- `./setup --parallel` passed. The feature branch was already up to date.
- `npm run browser -- controls` passed at 1280×800 and 375×812.
- `./verify full` passed in 334066 ms with 99 Rust tests, Rust formatting
  and Clippy, frontend types, formatting, lint and build, both Chromium
  viewports and 187 tooling tests.

## Operator follow-up

Keep the written rank color rules and worked examples in the glossary and
spec. The [project workflow](../../../AGENTS.md#project-workflow) applies
the full planning and dispatch sequence to acceptance corrections.

## Review corrections

Standards flagged the shared scale type and duplicate direction decisions.
Both reports and the scale factory now use `RankScale` from `types/results.ts`.
Compare selects the direction text, arrow and line style together.

Spec flagged the missing accessible count for → 0. The stricter Chromium
journey failed on the table arrow before the fix. After rebuilding assets,
`npm run browser -- controls` passed at both viewport sizes with “Unchanged
0 places” in the table and slope chart. TypeScript, formatting and lint passed.

CodeRabbit flagged the missing explanation under the Compare legend. Both
views now explain how each variant colors the shared pairs independently
and how the midpoint of tied places can give the same rank different colors.
The Chromium controls journey failed on the missing explanation before
the change. After rebuilding, `npm run browser -- controls` passed at
1280×800 and 375×812.

## Integration

Full verification passed. Independent CI passed full and Docker checks for
cb4b301126e0fc025a76865b0c7abeb5a7068d7d against
6a9f0bf5b0311bb9defcdd2e41f8becba518b50d.
Standards, Spec and CodeRabbit reported zero findings after corrections.
The review receipt passed before and after the feature fast-forward.
Operator acceptance remains pending.
