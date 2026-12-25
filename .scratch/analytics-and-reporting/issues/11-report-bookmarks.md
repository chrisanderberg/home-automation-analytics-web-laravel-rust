# 11: Carry selections between reports and support bookmarks

**What to build:** Let an operator carry a custom question into Compare and return to it through a bookmark or browser history.

Blocked by: 05, 06, 07, 10

Status: claimed

Branch: `t3/report-bookmarks` from `feature/analytics-and-reporting` at `a097a75dcf2bc61e570555f6122804ef4b63fcfc`.

[Analytics and reporting](../spec.md)

User stories: 16, 17, 18, 19, 22, 24

- [ ] Carry the Rankings variant into Baseline with a distinct active alternative when available. Carry selected models and conditions, including explicit archives, and support changing the comparison population directly.
- [ ] Recalculate both shared ranks and dependent displays over the selected population. Preserve explicit empty choices separately from defaults.
- [ ] Represent explicit selections by permanent identifier and view preferences in query parameters. Exclude evidence, names and credentials. Save no server preferences or historical snapshots.
- [ ] Verify with HTTP and Chromium that back, forward and reopening bookmarks restore the intended choices with current evidence. Reject out-of-scope or wrong-type references without exposing another control.
