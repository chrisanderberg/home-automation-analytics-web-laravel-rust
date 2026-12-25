# 06: Explore rankings on desktop and mobile

**What to build:** Let an operator explore the same results as a wide matrix or a compact sortable list.

Blocked by: 01

Status: resolved

Claimed on `t3/responsive-rankings` from `feature/analytics-and-reporting` at `f07769e7263587dfd1bca618123db4fe866f9d68`.

[Analytics and reporting](../spec.md)

User stories: 5, 6, 7, 14

- [x] Keep the matrix as default with sticky headings, horizontal scrolling and accessible emphasis using text alongside color.
- [x] Support a mobile-friendly list with sorting that preserves scores, global ranks, ties and unrankable pairs. Switching views uses the same displayed results.
- [x] Verify wide and narrow Chromium layouts with keyboard and touch, visible focus, readable headings and equivalent results across views.

## Implementation and verification

Matrix navigation and list switching each failed first in Chromium. The
matrix passed both widths before list work began. Both views now share
one result renderer and use the server's scores and ranks. The list starts
in global rank order with unrankable pairs last and also sorts by name.

`./verify full` passed on 2026-12-25, including Chromium at 1280×800 and
375×812 and 187 tooling tests. Synthetic evidence arriving during a report
left both views unchanged until reload, then both tied leaders retained
rank one after sorting. The feature branch was already up to date.

Merged the feature tip at `ab7269e` into the ticket branch. Chromium first
failed to inspect a missing result in the sorted list after new evidence
arrived. Both views now inspect the displayed result and retain archive
labels. The custom population journey verifies the archived pair's rank
and clears the list when defaults are restored. `./verify full` passed
at both widths, including all 187 tooling tests.

Spec review follow-up reproduced the hidden first Inspect button at
375×812 by hit-testing the focused button after scrolling fully right.
Keyboard focus now scrolls clear of the measured sticky row and column
headings. Chromium passed forward and reverse tabbing, including a short
viewport with vertical scrolling, and the existing touch and desktop
journeys. `./verify full` passed with all 187 tooling tests. Feature tip
`3754a68` was already included.

Landscape Spec follow-up reproduced a covered Inspect button at 812×375
with five models and ten 100-character condition names. Long headings now
wrap across wider columns with tighter line spacing. Chromium verified
the complete final name in its pinned heading and hit-tested all four
corners of focused Inspect buttons while tabbing forward and back after
scrolling both axes. Portrait and short-height checks also passed.
`./verify full` passed with all 187 tooling tests. Feature tip `3754a68` was already included.

Merged feature tip `f67e518` without conflicts. `./verify full` passed,
including Chromium coverage for keyboard focus, long headings in landscape,
movement summaries and slope charts, plus all 187 tooling tests.

The combined short-screen and long-heading regression failed first at
375×220. Short screens now give the matrix more height and reserve 4rem
below the sticky condition labels. Labels wrap and can scroll if needed.
Chromium passed at 375×220 and 375×320 with five models, All and ten
100-character conditions, one archived. It hit-tested all 55 focused
Inspect buttons, checked reverse navigation after scrolling both axes,
and verified the pinned archived label cleared the Model heading.
The earlier desktop, portrait and landscape journeys and `npm run check`
also passed.

## Integration

Independent CI passed full and Docker checks for
820190e0fe22ea4fb144b42bf69d11bd84b2d56e against
f67e5188e27a5d91c24f90b8e7c44d8057f7ef96. After the keyboard focus
fixes, Standards, Spec and CodeRabbit reported zero findings.
The review receipt passed before and after the feature fast-forward.
