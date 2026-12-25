# 04: Enforce experiment lifecycle during ingestion

**What to build:** Accept contributions only for a valid combination at the moment of acceptance and preserve ownership through changes to the experiment.

Blocked by: 01 Accept an authenticated evidence contribution

Status: resolved

Branch: t3/evidence-ingestion-lifecycle

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 4, 8, 10, 13, 14, 29

- [x] Distinguish unknown, deleted, wrong-type or cross-control references from otherwise valid but archived combinations with distinct 422 codes. Leave totals and fresh keys unchanged on rejection.
- [x] Verify renaming and name reuse never redirect pending submissions. Reactivation allows new contributions alongside retained totals. Overlapping conditions and All receive only explicitly submitted increments.
- [x] Protect the control and every affected definition from deletion while any evidence remains, even under archival. Unrelated entries remain eligible.
- [x] Exercise HTTP races with archive and deletion using clients sharing disposable SQLite. Require a consistent outcome, with no orphaned evidence or lost accepted contribution. Check duplicate precedence after archival.

## Comments

The first HTTP test reproduced invalid_combination for an archived model.
The acceptance transaction now distinguishes missing or mismatched references
from a matching combination with any archived member. Existing identity,
duplicate, deletion and serialization behavior passed the added coverage.

Setup with `./setup --parallel` passed. All 16 tests in
`cargo test --locked --test evidence` passed, including eight lifecycle
tests with independent clients sharing disposable SQLite. Both HTTP races
check the observed outcome and retry without requiring a particular winner.

The feature tip remained at eee610e. `./verify full` passed on 074aab2
in 294503 ms, including 69 Rust tests, formatting, strict Clippy,
frontend checks and build, Chromium and 174 tooling tests. Ticket remains
claimed for coordinator clean CI, review and integration.

Integrated 306e928faff1a51c869a8c9514f769b08991a48d into
feature/evidence-ingestion by fast-forward. Clean CI passed full verification
and Docker checks. Independent Standards and Spec reviews each reported zero
findings. CodeRabbit passed. The review receipt passed before and after integration.
