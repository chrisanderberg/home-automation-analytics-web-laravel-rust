# 03: Edit definitions safely

**What to build:** Correct control and definition metadata without changing identity or overwriting another operator’s work.

Blocked by: 02

Status: ready-for-agent

User stories: 10, 14, 15, 16, 18, 24, 27, 29

- [ ] Support all types including All and Default. Preserve identifiers, allow retaining a matched name and immediately release former names. Reusing a name never transfers the previous identifier.
- [ ] Enforce creation rules and ownership on direct edits. Reject concurrent name conflicts without partial changes and retain invalid input.
- [ ] Reject stale saves, retain the unsaved draft and show the latest values for review before resubmission. A second intervening change must still be detected.
- [ ] Use independent HTTP sessions to verify races and name reuse. Exercise ordinary edits, validation and conflicting drafts through desktop and mobile browsers.
