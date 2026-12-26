# 17: Rebuild the comparison slope chart

**What to build:** Open Compare on two independently ranked columns so the operator can follow a named pair from its baseline result to its alternative result.

Blocked by: 16

Status: resolved

Branch: `t3/comparison-slope-chart` from `feature/analytics-and-reporting` at `3f012f5b1679b8a37e8d3999607fb0748d361f93`.

[Analytics and reporting](../spec.md) · Stories 27–30, 34–36 · Decisions 31–33

- [x] Default to the slope chart while honoring explicit views, bookmarks and browser history. Keep the sortable table available and its sorting independent of both chart columns.
- [x] Show each shared pair once on each side with model, condition, score and colored competition rank. Sort each side best first, using alphabetical model and condition order within ties. Keep separate tied rows, tie labels and midpoint colors. Keep excluded pairs outside the chart.
- [x] Connect each pair’s matching endpoints with a straight solid black line. Place movement on the alternative side. Use black arrows and accessible direction and count labels across chart, table and summary. Preserve rank-based movement even when tied rows shift.
- [x] Verify actual endpoint positions and connections, ties, crossings, colors, filtering, Swap and explicit table navigation in desktop and mobile Chromium. Adapt the existing synthetic trial checks to the new default. Preserve existing selection behavior for the tracing work in ticket 18.

## Comments

### Implementation and verification

The approved Chromium journey first failed on the table default, then the
colored movement arrows, then the four shared buttons instead of eight named
endpoints. Each correction let the journey advance. Both viewport sizes
passed the focused controls journey and the isolated analytics walkthrough.
The chart checks compare rendered SVG coordinates with the centers of the
facing button edges after sorting, Swap and filtering. Light changes rows
while tied at rank one on both sides and still shows zero movement.

Both columns sort copies of the same shared rows. Each pair keeps one row
object across its two buttons and line, so selection from either side uses
the same identity. Ticket 18 can extend that selection with hover, focus,
dismissal and long-label refinements. The table keeps its own sort.

`./setup --parallel` passed. The feature branch was already up to date.
The first full run exposed an early read of tied endpoints after switching
views. The geometry check now waits for the figure. One retry failed in the
existing Rankings stale-selection step and another exited 143. No Rankings
changes were made. The final `./verify full` passed in 327697 ms, including
99 Rust tests, formatting, Clippy, frontend checks and build, Chromium at
1280×800 and 375×812, and 187 tooling tests.

## Integration

After launcher interruptions, independent CI passed full and Docker checks for
1cd7397f7fe105b673d332e85071f30e10b95170 against
3f012f5b1679b8a37e8d3999607fb0748d361f93.
Standards, Spec and CodeRabbit reported zero findings.
The review receipt passed before and after the feature fast-forward.
Operator acceptance remains pending.
