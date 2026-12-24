# 04: Archive and reactivate experiments

**What to build:** Suspend a control or retire a single definition and later restore it with its original identity.

Blocked by: 02

Status: ready-for-agent

User stories: 5, 10, 11, 12, 13, 15, 19, 20, 21, 29

- [ ] Archive and reactivate immediately without dialogs. Preserve identifiers and reserve archived names. Keep archived controls editable and allow new definitions while suspended.
- [ ] Default to active entries with archived counts and Show archived for controls and each definition type. Keep every entry reachable even when all are archived.
- [ ] Archived overrides readiness while missing active types remain visible. Suspending a control disables every combination. Reactivation preserves each child’s current status, including changes during suspension.
- [ ] Check direct requests, scope, uniqueness and transitions through HTTP. Exercise filters, archived defaults, creation while suspended, restoration and reload on desktop and mobile.
