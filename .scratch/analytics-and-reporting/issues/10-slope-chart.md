# 10: Visualize rank movement

**What to build:** Let an operator switch from the comparison table to a responsive slope chart to spot ranking reversals.

Blocked by: 07

Status: resolved

Branch: `t3/slope-chart` from `feature/analytics-and-reporting` at `749500d8d976d9fed27085ed73e566ba74cfd93e`.

[Analytics and reporting](../spec.md)

User stories: 36

- [x] Connect each compared pair’s baseline and alternative shared ranks. Make tied and overlapping results identifiable and keep exclusions outside the chart.
- [x] Preserve the same results across view changes. Reflect Swap and handle an empty shared population. Keep an accessible table equivalent.
- [x] Verify desktop and mobile Chromium results against table values, including ties, crossings, keyboard and touch access and non-color cues.

## Implementation and verification

Implementation commit `55d5aff65c8f87e2868e2bf7e4c500ca9bd855df` uses the table’s sorted shared rows. Each pair can be selected independently, including pairs sharing both endpoints. Axis labels and pair controls mark ties. Direction, dashed falls and movement text distinguish changes without color.

- Synthetic Chromium first failed at the missing chart control, then passed for keyboard and touch. A second failing journey caught Swap resetting the view. Compare now retains the view across variant requests while pending selections hide stale results.
- Desktop 1280×800 and mobile 375×812 verified crossing and coincident line positions, the excluded leader, unchanged rank, sorted table access, Swap, empty results, overlapping requests, history and failure recovery.
- Parallel setup passed. Merging `feature/analytics-and-reporting` reported already up to date at the original base.
- `./verify full` passed in 390.66 seconds with formatting, Clippy, 94 Rust tests, frontend checks and build, Chromium and 187 tooling tests.

## Feature sync

Merged `ab7269e7` into the ticket branch at `58edb271` with the original base preserved.
The archived variant check failed with generic chart headings and passed once the axes reused the comparison labels.
`./verify full` passed, including desktop and mobile Chromium and 187 tooling tests.

## Integration

Independent CI passed full and Docker checks for
`abcff606673fcd5e6cd6320f5f3e626ac71a411e` against
`ab7269e7dc5eab73b27a9641acb5f7a3b31d9759`. After the chart and table
began sharing the movement presentation helper, Standards, Spec and
CodeRabbit each reported zero findings. The review receipt passed before
and after the fast-forward to `feature/analytics-and-reporting`.
