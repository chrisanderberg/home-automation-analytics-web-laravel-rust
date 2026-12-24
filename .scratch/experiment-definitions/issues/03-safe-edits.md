# 03: Edit definitions safely

**What to build:** Correct control and definition metadata without changing identity or overwriting another operator’s work.

Blocked by: 02

Status: claimed

User stories: 10, 14, 15, 16, 18, 24, 27, 29

- [x] Support all types including All and Default. Preserve identifiers, allow retaining a matched name and immediately release former names. Reusing a name never transfers the previous identifier.
- [x] Enforce creation rules and ownership on direct edits. Reject concurrent name conflicts without partial changes and retain invalid input.
- [x] Reject stale saves, retain the unsaved draft and show the latest values for review before resubmission. A second intervening change must still be detected.
- [x] Use independent HTTP sessions to verify races and name reuse. Exercise ordinary edits, validation and conflicting drafts through desktop and mobile browsers.

## Comments

Claimed on t3/experiment-definition-safe-edits at feature/experiment-definitions base 401752c6d27f73819b947c0139f02700e97025fd. Approved boundaries include independent HTTP/Inertia/JSON sessions for atomicity, desktop and mobile Chromium for draft recovery, trial and Docker for persistence with private synthetic fixtures.

### Implementation and verification

- Control PUT initially returned 405. The rename and reuse test passed after adding the update route and metadata revision. Concurrent edits initially returned two redirects. Checking the affected row count now rejects the stale draft. Two edits claiming the same folded name initially produced a 500. The transactional uniqueness check now returns a name error and preserves the losing entry.
- Child PUT initially returned 404 for valid owners. Scoped updates now pass for models, All and Default, including foreign control rejection, identity continuity, reuse, repeated name conflicts and stale saves. Direct edits reject missing revisions and invalid metadata. Migration 000007 follows 000006 and is included in the earlier-history recovery fixture.
- Chromium first failed at the missing edit action, then at the missing latest values. Both viewports now edit all four types, retain invalid input and use a separate browser context to change the same model twice. Each conflict requires review before saving the retained draft. The journey waits for the edit form to close before checking saved text.
- Merging feature/experiment-definitions reported already up to date at the claimed base. Setup with --parallel passed. The first full run stopped after 77.073 seconds on an existing three-field assertion. Updated that test to check the exact public fields including revision. Full verification passed at 79540fce42f4301bbdb4829f6d55fa89280d0345 in 439.803 seconds, including 22 Rust tests, frontend checks and build, both Chromium viewports and 155 tooling tests.
- Docker verification started at 1fc61168b60b625c11c2a715461e9513ad957cf5 and passed in 756.971 seconds with 5 lifecycle, 7 deployment and 11 recovery tests. Only the Rust test assertion changed during Docker verification. The overlapping verification runs took 756,999 ms of wall time. Only this ticket changed afterward.
- Status remains claimed for coordinator CI and independent reviews. Recheck migration ordering if another migration integrates first.
