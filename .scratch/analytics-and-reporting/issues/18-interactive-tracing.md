# 18: Interactive tracing and responsive presentation

**What to build:** Let the operator trace one pair across both variants with a pointer, keyboard or touch and inspect the chart on a narrow screen.

Blocked by: 17

Status: resolved

Branch: `t3/interactive-tracing` from `feature/analytics-and-reporting` at `47fbbc28ad4193c3b558c91225c06ba7f6bbb6b8`.

[Analytics and reporting](../spec.md) · Stories 28, 30, 36 and 45 · Decisions 34–35

- [x] Hovering or focusing either endpoint emphasizes both endpoints and thickens the matching black line. Fade unrelated lines and restore the normal display when temporary highlighting ends.
- [x] Pin a pair from either side by click, tap or keyboard. Keep the highlight after focus or pointer leaves, allow switching pairs and provide keyboard and touch dismissal.
- [x] Keep both columns and their lines aligned through wrapping, resizing, filtering, refresh and Swap. Support compact spacing and horizontal scrolling when needed on narrow screens. Keep the table accessible.
- [x] Verify these interactions and long labels in desktop and mobile Chromium. Update and run the synthetic walkthrough, including the filtered Evening lighting reversal, archived Timer, tracing, Swap and agreement with the table.

## Comments

### Implementation and verification

The Chromium journey first failed when hovering a crossing, then on
dismissal after focus moved, then on local scrolling at 280 px. The focused
controls run passed at both viewport sizes after each correction. A final
mixed-input check caught a stationary pointer overriding Tab. Moving focus
now clears the prior hover. A pin takes precedence until either matching
endpoint is activated again, Escape is pressed or a different pair is pinned.

The chart retains independent rank ordering and equal-height grid rows.
Both columns and the SVG scroll together below an 18 rem minimum width.
Chromium measures line ends against the buttons after refreshing with
100-character names, scrolling, resizing, filtering and Swap.

The updated synthetic walkthrough passed at both viewport sizes. It traces
Fixed time / All from third to first with Weekday selected and Weekend
excluded, switches to archived Timer, dismisses from the opposite end,
then traces from the alternative after Swap and checks the table.

`./setup --parallel` passed. The feature tip was unchanged. Final
`./verify full` passed in 336087 ms, including formatting, Clippy, 99 Rust
tests, frontend checks and build, desktop and mobile Chromium (including
the mixed-input regression), and 187 tooling tests.

### Assembled feature review correction

Story 11 requires a warning for one-direction estimates. Both Chromium
controls journeys failed on the missing endpoint warnings. The chart now
shows the same status as the table on the affected side. Desktop and mobile
passed with synthetic 100% and 0% estimates, unflagged opposite endpoints
and line alignment before and after Swap. TypeScript, Vite Plus checks
and the production frontend build passed.

## Integration

Independent CI passed full and Docker checks for
3deb4f72f85647d341ce259680786de68e89fff5 against
47fbbc28ad4193c3b558c91225c06ba7f6bbb6b8.
Standards, Spec and CodeRabbit reported zero findings.
The review receipt passed before and after the feature fast-forward.
Operator acceptance remains pending.
