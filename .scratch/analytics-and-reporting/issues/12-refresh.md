# 12: Refresh reports safely as evidence and definitions change

**What to build:** Let an operator inspect a stable report and deliberately refresh it after another session changes the experiment.

Blocked by: 11

Status: resolved

Branch: `t3/refresh-analytics-reporting` from `feature/analytics-and-reporting` at `4ec2e248435e27f1b4a40146d855bc318dced672`.

[Analytics and reporting](../spec.md)

User stories: 21, 22, 23

- [x] Show generation time. Generate a coherent report on open, selection change or manual refresh. Keep inspection, sorting and view changes stable without polling.
- [x] Reconcile permanent identifiers within the control and type. Follow active membership for defaults, preserve valid explicit choices and label newly archived definitions. Explain removals without substituting a name match or broadening an emptied selection.
- [x] Verify with concurrent HTTP clients and Chromium across both reports, including submissions, resets, renames, archival, deletion, same-name replacements and stale bookmarks. Confirm a refreshed view consistently updates all displayed results.

## Implementation and verification

Both reports show the server generation time and refresh the current query
through the same Inertia visit used for selection changes. The existing
transactions supply the complete report. Presentation changes still use
the displayed data. Missing choices are explained by type, without exposing
foreign names. An explicit alternative reserves its identifier when Compare
chooses a default baseline.

The two-client HTTP test first failed on missing generation time. It now
checks complete responses against the states before and after a submission
and a reset. A separate failing case showed an implicit baseline taking
the explicit alternative. Both focused Rust cases passed after the fixes.

Chromium first failed at manual refresh and then at missing explanations
for stale population and baseline choices. The focused journey passed at
1280×800 and 375×812, including keyboard and touch refresh, sorting,
inspection, history, bookmarks, renaming, archive labels, reset, deletion
and same-name replacement across sessions. The reset removes the chart
and movement summary and moves the pair into exclusions.

`./setup --parallel`, `git diff --cached --check` and `./verify full`
passed. Full verification took 312522 ms and covered formatting, Clippy,
98 Rust tests, frontend checks and build, both Chromium sizes and 187
tooling tests. The feature branch was already merged at the recorded
base.

### Review follow-up on browser history

Chromium reproduced both stale reports before the fix. Back reopened a
sorted Rankings list without a newly tied leader. Forward reopened a
Compare table with a pair that another session had reset. The shared
selection hook now requests the restored choices when Inertia navigates
through history or the browser restores a cached document. The request
replaces the current entry, preserving Forward navigation. Changing the
presentation and inspecting results continue to use the open report.

The focused Chromium journey passed at both sizes. Full verification
also checks that returning from Experiment regenerates Rankings at the
same URL.

`./verify full` passed in 269591 ms with 98 Rust tests, frontend checks
and build, both Chromium sizes and 187 tooling tests. The staged diff
passed `git diff --cached --check`.

## Integration

Independent CI passed full and Docker checks for
`0bec65dff0dd7ddc4d9b0b0d37ede8a679ec3347` against
`4ec2e248435e27f1b4a40146d855bc318dced672`. After both browser history
fixes, Standards, Spec and CodeRabbit each reported zero findings.
The review receipt passed before and after the fast-forward to
`feature/analytics-and-reporting`.
