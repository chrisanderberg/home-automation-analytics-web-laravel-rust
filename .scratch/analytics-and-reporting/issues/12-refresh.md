# 12: Refresh reports safely as evidence and definitions change

**What to build:** Let an operator inspect a stable report and deliberately refresh it after another session changes the experiment.

Blocked by: 11

Status: claimed

Branch: `t3/refresh-analytics-reporting` from `feature/analytics-and-reporting` at `4ec2e248435e27f1b4a40146d855bc318dced672`.

[Analytics and reporting](../spec.md)

User stories: 21, 22, 23

- [ ] Show generation time. Generate a coherent report on open, selection change or manual refresh. Keep inspection, sorting and view changes stable without polling.
- [ ] Reconcile permanent identifiers within the control and type. Follow active membership for defaults, preserve valid explicit choices and label newly archived definitions. Explain removals without substituting a name match or broadening an emptied selection.
- [ ] Verify with concurrent HTTP clients and Chromium across both reports, including submissions, resets, renames, archival, deletion, same-name replacements and stale bookmarks. Confirm a refreshed view consistently updates all displayed results.
