# 18: Interactive tracing and responsive presentation

**What to build:** Let the operator trace one pair across both variants with a pointer, keyboard or touch and inspect the chart on a narrow screen.

Blocked by: 17

Status: claimed

Branch: `t3/interactive-tracing` from `feature/analytics-and-reporting` at `47fbbc28ad4193c3b558c91225c06ba7f6bbb6b8`.

[Analytics and reporting](../spec.md) · Stories 28, 30, 36 and 45 · Decisions 34–35

- [ ] Hovering or focusing either endpoint emphasizes both endpoints and thickens the matching black line. Fade unrelated lines and restore the normal display when temporary highlighting ends.
- [ ] Pin a pair from either side by click, tap or keyboard. Keep the highlight after focus or pointer leaves, allow switching pairs and provide keyboard and touch dismissal.
- [ ] Keep both columns and their lines aligned through wrapping, resizing, filtering, refresh and Swap. Support compact spacing and horizontal scrolling when needed on narrow screens. Keep the table accessible.
- [ ] Verify these interactions and long labels in desktop and mobile Chromium. Update and run the synthetic walkthrough, including the filtered Evening lighting reversal, archived Timer, tracing, Swap and agreement with the table.

## Comments
