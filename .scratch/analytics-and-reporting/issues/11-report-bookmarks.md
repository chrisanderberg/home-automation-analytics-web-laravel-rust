# 11: Carry selections between reports and support bookmarks

**What to build:** Let an operator carry a custom question into Compare and return to it through a bookmark or browser history.

Blocked by: 05, 06, 07, 10

Status: resolved

Branch: `t3/report-bookmarks` from `feature/analytics-and-reporting` at `a097a75dcf2bc61e570555f6122804ef4b63fcfc`.

[Analytics and reporting](../spec.md)

User stories: 16, 17, 18, 19, 22, 24

- [x] Carry the Rankings variant into Baseline with a distinct active alternative when available. Carry selected models and conditions, including explicit archives, and support changing the comparison population directly.
- [x] Recalculate both shared ranks and dependent displays over the selected population. Preserve explicit empty choices separately from defaults.
- [x] Represent explicit selections by permanent identifier and view preferences in query parameters. Exclude evidence, names and credentials. Save no server preferences or historical snapshots.
- [x] Verify with HTTP and Chromium that back, forward and reopening bookmarks restore the intended choices with current evidence. Reject out-of-scope or wrong-type references without exposing another control.

## Implementation and verification

Rankings and Compare share scoped population and variant resolution. Explicit
empty populations use `none`. The reusable `compareHref` carries the selected
baseline and explicit model and condition IDs. Presentation changes use
Inertia history with the displayed results. Opening a bookmark reads current
evidence.

The HTTP test initially returned alternative rank 3 for Fixed alone. It now
returns rank 1 on both sides. Wrong-type and foreign selections produce no
pairs. Chromium initially lost the Rankings list and sort preferences. Both
desktop and mobile now cover bookmarks, back and forward, archived choices,
rapid selection changes, and a score that stays at 60% until reopening
the bookmark shows 40%.

On 2026-12-25, `./setup --parallel`, `git diff --check` and `./verify full`
passed. Full verification took 316 seconds and included formatting, Clippy,
97 Rust tests, frontend checks and build, both Chromium sizes and 187 tooling
tests. The feature branch was already merged at the recorded base. Ticket
remains claimed for independent review and integration.

## Reconciliation with ticket 14

Merged feature commit `8dc92ddb43e2194693799cc6e40bbf3d10f6989a` into
the ticket branch, retaining the original claim base. Chromium failed the
carry-over journey with the default Compare destination. Rankings now passes
`compareHref` to ControlNavigation. Chromium checks that exactly one Compare
link exists and follows it from the Control navigation using Enter or touch.
The archived baseline, distinct alternative and explicit empty model choice
survive the visit.

The focused Chromium run and `git diff --cached --check` passed.
`./verify full` passed in 262063 ms, including Rust checks and tests,
frontend checks and build, desktop and mobile Chromium (downloads, matrix
focus and touch, history and bookmarks), and 187 tooling tests.

## Pending selections

Chromium reproduced both CodeRabbit findings with synthetic requests held
open. Compare lost its empty alternative while the baseline changed, and
Rankings kept the archived variant while restoring defaults. Pending choices
now follow Rust's variant selection rules. Only omitted choices use active
defaults. Explicit unavailable choices stay empty, and the alternative
excludes the baseline.

The focused Chromium journey passed at both viewport sizes. It checks both
empty slots and disabled Swap, restores Compare with one active variant,
and opens Compare during a Rankings reset to verify the default baseline
and distinct active alternative. Back still restores the archived choice.

`./verify full` passed in 263976 ms, including formatting, Clippy, 97 Rust
tests, frontend checks and build, both Chromium sizes and 187 tooling tests.
`git diff --cached --check` passed.

## Integration

Independent CI passed full and Docker checks for
`d39bc38c25e71555cd86f3ac44b7bb99d60e6db1` against
`8dc92ddb43e2194693799cc6e40bbf3d10f6989a`. After both pending selection
fixes, Standards, Spec and CodeRabbit each reported zero findings.
The review receipt passed before and after the fast-forward to
`feature/analytics-and-reporting`.
