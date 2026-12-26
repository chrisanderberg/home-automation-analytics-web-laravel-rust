# 16: Make ranks and movement easy to scan

Status: claimed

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
