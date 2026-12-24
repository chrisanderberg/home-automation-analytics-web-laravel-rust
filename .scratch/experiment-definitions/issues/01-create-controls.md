# 01: Create and browse controls

**What to build:** Open a shared collection at the home page and create a persistent control with its own management page.

Blocked by: None

Status: ready-for-agent

User stories: 1, 2, 3, 4, 5, 6, 11, 14, 15, 27, 28, 29

- [ ] An empty installation offers Create your first control and a separate, clearly labelled synthetic comparison. The existing comparison and trial selection still work without seeding controls.
- [ ] Create the control, All condition and Default evaluation variant atomically with permanent identifiers and no model. Show an Incomplete summary, counts, all three groups and the missing model on the detail page.
- [ ] Require a nonblank name up to 100 characters after trimming and collapsing Unicode whitespace. Preserve capitalization, enforce installation-wide Unicode case-insensitive uniqueness even under concurrent writes, and limit optional descriptions to 2,000 characters.
- [ ] Keep invalid drafts, explain safe metadata entry and document shared, unauthenticated browser access on a trusted home network. Keep submitted metadata and request contents out of diagnostics.
- [ ] Use HTTP tests for boundaries, conflicting creates, persistence and visibility from a second session. Exercise empty setup, validation recovery, navigation, reload and the separate comparison in desktop and mobile Chromium.
