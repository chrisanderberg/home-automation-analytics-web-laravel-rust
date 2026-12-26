# 17: Rebuild the comparison slope chart

**What to build:** Open Compare on two independently ranked columns so the operator can follow a named pair from its baseline result to its alternative result.

Blocked by: 16

Status: claimed

Branch: `t3/comparison-slope-chart` from `feature/analytics-and-reporting` at `3f012f5b1679b8a37e8d3999607fb0748d361f93`.

[Analytics and reporting](../spec.md) · Stories 27–30, 34–36 · Decisions 31–33

- [ ] Default to the slope chart while honoring explicit views, bookmarks and browser history. Keep the sortable table available and its sorting independent of both chart columns.
- [ ] Show each shared pair once on each side with model, condition, score and colored competition rank. Sort each side best first, using alphabetical model and condition order within ties. Keep separate tied rows, tie labels and midpoint colors. Keep excluded pairs outside the chart.
- [ ] Connect each pair’s matching endpoints with a straight solid black line. Place movement on the alternative side. Use black arrows and accessible direction and count labels across chart, table and summary. Preserve rank-based movement even when tied rows shift.
- [ ] Verify actual endpoint positions and connections, ties, crossings, colors, filtering, Swap and explicit table navigation in desktop and mobile Chromium. Adapt the existing synthetic trial checks to the new default. Preserve existing selection behavior for the tracing work in ticket 18.

## Comments
