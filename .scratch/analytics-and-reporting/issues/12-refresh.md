# 12: Refresh reports safely as evidence and definitions change

**What to build:** Let an operator inspect a stable report and deliberately refresh it after another session changes the experiment.

Blocked by: 11

Status: claimed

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
base. Ticket remains claimed for independent review and integration.
