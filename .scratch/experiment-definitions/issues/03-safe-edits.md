# 03: Edit definitions safely

**What to build:** Correct control and definition metadata without changing identity or overwriting another operator’s work.

Blocked by: 02

Status: resolved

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

### Standards corrections

- Rechecked the feature tip at 401752c6d27f73819b947c0139f02700e97025fd before verification. Git reported already up to date. Migration 000007 follows 000006.
- Laravel for Rust 0.4.0 supports grouped scoped bindings and model-specific fills with a skipped revision. All four updates use the submitted revision only to match the current row and increment it atomically. Child writes still use the control relationship inside the transaction. The public control update precedes the private readiness helper.
- Used existing regression coverage for this refactor. All 13 focused controls tests passed in 5.959 seconds. On e6474041395decfe507c3cd4d42b39a935e0ba43, ./verify full passed in 407.728 seconds including 22 Rust tests, frontend checks and build, desktop and mobile Chromium with repeated stale drafts, and 155 tooling tests.
- The overlapping ./verify docker run failed after 627.729 seconds in Recovery.test_replacement. The isolated test passed in 9.790 seconds. The complete Docker rerun on the same unchanged commit passed in 268.60 seconds with 5 lifecycle, 7 deployment and 11 recovery tests. The first failure remains unexplained. Only this ticket changed afterward. Status remains claimed.

### Shared types and browser isolation

- Moved Entry into resources/js/types/controls.ts for the controls component and Show page. Both independent Chromium sessions now share the same context routing, service worker block, five-second timeout, viewport and explicit touch setting.
- Before the correction, a temporary synthetic cross-origin fetch in the second session allowed both viewport journeys to pass. Afterward, probing each session separately failed the journey at the cross-origin check without printing the URL. Removed the probes before normal verification.
- On fa1dfad, full passed in 197.92 seconds. Stopped the initial Docker run during recovery after ticket 05 integrated. Merged feature/experiment-definitions at a1ebd79d7f49c565a4a71f01f6f51855a302b775, preserving Copy ID, clipboard fallback and safe edits. Original base remains 401752c6d27f73819b947c0139f02700e97025fd.
- On 97a88f098ed7f8f8f85ebe945bffe866649b4984, ./verify full passed in 268.82 seconds with 22 Rust tests, frontend checks and build, both Chromium viewports and 155 tooling tests. The overlapping ./verify docker passed in 357.38 seconds with 5 lifecycle, 7 deployment and 11 recovery tests including replacement. Only this ticket changed afterward. Status remains claimed.

### Standards follow-up after ticket 05

- Distinguished edit and copy keys with separate prefixes while keeping the control ID in both so navigation resets their state. Child entries already use keyed list items. Confirmed feature tip a1ebd79 is an ancestor.
- The first full run stopped on JSX formatting after 2.855 seconds. Applied the formatter and reran ./verify full on a19161d738935700e8cefb2aba6e80746614273a. It passed in 189.36 seconds including 22 Rust tests, frontend checks and build, existing desktop and mobile Chromium journeys and 155 tooling tests.
- ./verify docker passed in 257.12 seconds including lifecycle, deployment and recovery. It began before the formatting-only amendment and overlapped both full runs. Status remains claimed.

### Integration

- Independent clean full and Docker CI passed, including recovery. Standards reported three, two, one and zero findings over four rounds. Spec reported zero throughout. CodeRabbit reported zero findings.
- Fast-forwarded feature/experiment-definitions to 07abe92fc605be4f6b97f8b16d992dacd2fc33d0. Review passed on the source and destination. No outstanding findings.

### Assembled feature correction

The two-session Chromium journey failed when saving an edit after another browser deleted the condition and reused its name. The editor now keeps both fields in memory for copying or dismissal, explains permanent identifier retirement and prevents another submission. Open definition editors remain keyed to the original identifier across refreshed props. No server or storage changes.

The production build passed the focused welcome journey at 1280×800 and 375×812. It checks 404 responses for edits to a deleted definition, a deleted control and a definition whose parent disappeared. It also checks a refresh that removes the edited row, unchanged same-name replacements, validation and repeated stale revisions.

On 064536aca235af85e3e837070cea4142e71b7a79 with TMPDIR=/var/tmp and taskset -c 0-7, concurrent verification passed. `./verify full` took 236,066 ms with 47 Rust tests, frontend checks, production assets, both Chromium sizes and 174 tooling tests. `./verify docker` took 296,561 ms with 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.

### Assembled feature CodeRabbit corrections

On 4dc4fb8a03ff0a2c8f4e307ea542026b564c3011, the new Chromium assertion failed on the editable name's missing required state. The new HTTP regression accepted a stale control edit after archival with a 302 instead of rejecting it with a 422.

Implementation f56698d96675066d865caa828aa6bacd62baf8a5 exposes required names except on retired read-only drafts and marks the typed control deletion confirmation as required. Both Chromium sizes passed against rebuilt production assets. They also check that invalid drafts survive concurrent archival with validation errors visible and saving disabled pending review. All 26 controls tests passed, including archive and restore across all four entry types.

With TMPDIR=/var/tmp and taskset -c 0-7, concurrent verification passed on the implementation tree. `./verify full` took about 250 seconds with 48 Rust tests, frontend checks, a production build, Chromium at 1280×800 and 375×812 and 174 tooling tests. `./verify docker` took about 445 seconds with 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.

### Assembled feature CodeRabbit field errors

Chromium failed on the blank name's missing alert ID. A 2,001-character description also triggered HTTP 500 before the validation message could appear. Laravel for Rust 0.4.0 documents the cookie limit for flashed input in session.md and the dont_flash setting in errors.md. Inertia keeps the draft, so the app excludes name and description from flashed old input to avoid overflowing the cookie.

Commit 67285fc0c3186d7cea22325717423651c525b1ce keeps each field's help ID and adds its unique alert ID only while the error is displayed. Rebuilt production assets passed Chromium at 1280×800 and 375×812, including draft retention, name error clearing, description validation and the deletion confirmation checks in ticket 11.

With TMPDIR=/var/tmp and taskset -c 0-7, concurrent verification passed. `./verify full` took 250 seconds including the production build, both Chromium sizes and 174 tooling tests. `./verify docker` took 448 seconds with 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.

### Assembled feature CodeRabbit recheck of concurrent deletion

On 6c8baa2af530399ba8717dac88cb5c372c8ebc00, two independent Chromium sessions reproduced draft loss at 1280×800 and 375×812. One session replaced All or Gate under the same name. Archive and confirmed Delete in the original editor each received HTTP 404 and replaced the editor with the error page. Save retained the fields but left actions for the retired identifier. The server binds by identifier and returns an Inertia error page. The installed Inertia client skips applying that page when the visit's HTTP exception callback returns false.

Implementation f328496c8c54eddbf9be400a2e342d1109c61da9 shares the 404 handler across each entry's actions. Both viewports passed with rebuilt production assets. They check read-only fields, dismissal, absence of stale actions and dialogs, and unchanged active replacements after a fresh visit. Drafts remain in component memory. Server behavior and storage are unchanged.

With TMPDIR=/var/tmp and taskset -c 0-7, concurrent verification passed on the implementation tree. `./verify full` took 239 seconds with 48 Rust tests, frontend checks, production build, both Chromium sizes and 174 tooling tests. `./verify docker` took 298 seconds with 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.

### Assembled feature correction for competing writes

Both independent reviews of acd61875afd4f6c97a73872bc45c1598606cc94b found that the controls races ran inside Laravel's in-memory rollback transaction. In the simultaneous edit test, a second application using the default fixture received 404 instead of 200 when opening the control the first had created.

Commit 80a67abad636cdb9b73c9bb72a46806115f40e1f moves all eight competing HTTP cases to the standalone Tokio suite. Each case migrates a private temporary SQLite file. Two applications with separate connection pools and memory sessions open the same file. The second client now reads the committed control, one edit succeeds and the stale edit receives a revision error. The suite also covers competing renames, duplicate control and definition creation, parent and child archival, duplicate archive and restore, rename against deletion and double control deletion. The three existing deletion-during-creation cases retain their writer lock and notification and verify the replacement through the second client. No production code or Laravel refresh_database setup changed.

All 19 routine controls tests and 11 concurrency tests passed. The concurrency suite passed 25 additional consecutive runs. With TMPDIR=/var/tmp and CPUs 0–7, concurrent verification passed on the implementation commit. `./verify full` took 245,062 ms including 52 Rust tests, frontend checks and build, Chromium at 1280×800 and 375×812 and 174 tooling tests. Production assets were rebuilt after tooling. `./verify docker` took 298,832 ms including 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.
