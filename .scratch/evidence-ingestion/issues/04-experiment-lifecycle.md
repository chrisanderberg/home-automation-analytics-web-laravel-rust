# 04: Enforce experiment lifecycle during ingestion

**What to build:** Accept contributions only for a valid combination at the moment of acceptance and preserve ownership through changes to the experiment.

Blocked by: 01 Accept an authenticated evidence contribution

Status: claimed

Branch: t3/evidence-ingestion-lifecycle

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 4, 8, 10, 13, 14, 29

- [ ] Distinguish unknown, deleted, wrong-type or cross-control references from otherwise valid but archived combinations with distinct 422 codes. Leave totals and fresh keys unchanged on rejection.
- [ ] Verify renaming and name reuse never redirect pending submissions. Reactivation allows new contributions alongside retained totals. Overlapping conditions and All receive only explicitly submitted increments.
- [ ] Protect the control and every affected definition from deletion while any evidence remains, even under archival. Unrelated entries remain eligible.
- [ ] Exercise HTTP races with archive and deletion using clients sharing disposable SQLite. Require a consistent outcome, with no orphaned evidence or lost accepted contribution. Check duplicate precedence after archival.
