# 04: Archive and reactivate experiments

**What to build:** Suspend a control or retire a single definition and later restore it with its original identity.

Blocked by: 02

Status: resolved

Base: feature/experiment-definitions 401752c6d27f73819b947c0139f02700e97025fd

Branch: t3/archive-experiment-definitions

User stories: 5, 10, 11, 12, 13, 15, 19, 20, 21, 29

- [x] Archive and reactivate immediately without dialogs. Preserve identifiers and reserve archived names. Keep archived controls editable and allow new definitions while suspended.
- [x] Default to active entries with archived counts and Show archived for controls and each definition type. Keep every entry reachable even when all are archived.
- [x] Archived overrides readiness while missing active types remain visible. Suspending a control disables every combination. Reactivation preserves each child’s current status, including changes during suspension.
- [x] Check direct requests, scope, uniqueness and transitions through HTTP. Exercise filters, archived defaults, creation while suspended, restoration and reload on desktop and mobile.

### Implementation handoff

- Low released the claim before setup over migration ordering. Medium resumed at the original base. Reserve 000007 for editing and append 000008 after the existing control archive migration. Keep strict recovery history validation intact.
- Approved seams are HTTP/Inertia and discovery JSON for persisted state, ownership and concurrent requests, desktop and mobile Chromium for interaction, and synthetic Docker recovery for upgrade and backup compatibility. Ticket 03 supplies editing and 05 supplies Copy ID.

### Implementation evidence

- Setup with ./setup --parallel passed at the seven-migration base. Control and scoped definition PUT requests first failed with 404. Both passed after implementing archive resources and DELETE for reactivation. Discovery JSON now observes the browser management write. HTTP tests cover retained identifiers, name reservation, wrong-parent rejection, concurrent control and model suspension, active counts, all missing types, and changes during suspension. Archive writes touch only the selected lifecycle flag. Archived controls retain management access. Editing itself depends on 03 and needs assembled verification.
- Chromium first failed at the archive step. Desktop and mobile then passed through hiding the only model and control, independent Show archived counts and filters, archiving All and Default, adding Twilight while suspended, restoring entries, and reloading the original control.
- The earlier-history Docker fixture failed backup when it retained 000008 after removing preceding migrations. Corrected the fixture to omit the new migration too. Production recovery validation is unchanged. Docker restored a synthetic pre-000008 backup, upgraded the suspended control with all four identities retained and children active, then round-tripped independent child states through a second backup.
- Feature tip 401752c6d27f73819b947c0139f02700e97025fd was already included before verification. Verified 7bb1dc00e8c82a2f19c8fffdd08cbaac1521b953 with ./verify full (533,245 ms, 19 Rust tests, frontend checks and build, both Chromium widths, 155 tooling tests) and ./verify docker (737,435 ms, 5 lifecycle, 7 deployment and 12 recovery tests). Both passed. Parallel verification spanned 741,863 ms. Only this ticket changed afterward.
- Claimed pending coordinator CI, reviews and integration. Include 000007 before 000008 when assembling editing and archive work. Intermediate branch databases containing 000008 without 000007 are not an upgrade source for that assembled history.

### Standards correction

- Replaced six separate binding declarations with one scoped route group following Laravel for Rust 0.4.0 models.md lines 847–854. The existing HTTP test exercises PUT and DELETE for models, conditions and variants, verifying 404 for the wrong control and successful transitions for the owner. No behavior gap required a new test.
- The feature merge was already up to date at 401752c6d27f73819b947c0139f02700e97025fd. Migration 000008 is unchanged. On 1ef476c6c8dfc36ea5a9f66df15768dbc6e852e7, ./verify full passed in 340,280 ms including both Chromium widths and 155 tooling tests. Concurrent ./verify docker passed in 698,722 ms including lifecycle, deployment and recovery. Only this claimed ticket changed afterward.

### Feature update through ticket 05

- Merged feature/experiment-definitions a1ebd79d7f49c565a4a71f01f6f51855a302b775 into 04. Preserved the shared scoped archive binding and migration 000008. Ticket 03 remains separate.
- Focused Chromium failed at Copy ID for model Sunset before placing Copy ID in the filtered definition list (8,390 ms). Afterward, ./verify focused browser welcome passed in 10,947 ms. Desktop keyboard and mobile touch use explicit hasTouch settings. The journey checks that hidden models have no copy action, shows and copies the archived model and suspended control, selects the archived ID manually without clipboard access, and compares IDs after restoration and reload. Both original fallback cases remain covered.
- ./verify focused rust archived passed both HTTP tests in 700 ms. On a2387ef4c4bfb40063395c4c407352ea89082aa8, ./verify full passed in 262,657 ms with 19 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. Concurrent ./verify docker passed in 356,728 ms with 5 lifecycle, 7 deployment and 12 recovery tests.
- Only this claimed ticket changed after verification. Integration follows 03.

### Combined verification through ticket 03

- Merged feature/experiment-definitions 8ea887d14e49728363019be52859f800854bb3a9 into 7711eff8cb99d06dbd5f4348ffc439d668262089. Nested edits and archive transitions share scoped bindings. Filtered entries use the shared revision-bearing Entry type. Control edit and copy actions retain distinct keys.
- ./verify focused rust archived_metadata failed with 405 before restoring edit routes (1,600 ms), then passed (4,117 ms). Editing a suspended control and an archived condition preserves suspension, child identity and status, and rejects both stale drafts. All 16 controls HTTP tests passed (397 ms), including ownership, archived name reservation and independent reactivation.
- ./verify focused browser welcome failed at the condition edit before wiring EditMetadata into the filtered list (8,642 ms), then passed (12,941 ms). Both isolated Chromium sizes exercise conflicting edits, rename the suspended control and all three archived child types, check copied IDs and manual fallback, and restore and reload. Mobile uses explicit touch.
- Verified merge 0a9d754e2ab8733e65f53d7873d76154caa30d6d. ./verify full passed in 195,304 ms with 25 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. ./verify docker passed in 403,884 ms with 5 lifecycle, 7 deployment and 12 recovery tests. Concurrent span was 403,895 ms. The synthetic pre-000008 upgrade retains 000007 and the earlier-history fixture omits both. Strict recovery checks are unchanged. No retained database was reset.
- Only this claimed ticket changed afterward. Coordinator CI, reviews and integration remain pending.

### Corrective verification after Spec review

- Ticket 03 draft retention failed when the default filter removed a concurrently archived row. Before the fix, the two-session Chromium journey failed at the stale model step on desktop (9,303 ms) and mobile (8,969 ms). The mobile run used the same disposable browser runner directly because the focused command stops at the first failure. The invalid condition draft also failed on the original UI on mobile (8,976 ms).
- An open definition editor now keeps its own row visible until cancellation or a successful save. Counts still use archive status. The stale model journey passed in 13,351 ms. Expanded ./verify focused browser welcome passed in 15,429 ms at both sizes, including another rename during review, Copy ID, missing model readiness, invalid condition and evaluation variant drafts, unrelated archived siblings, filter toggles and hiding after close. Both sessions retain the origin guard.
- Feature tip 8ea887d14e49728363019be52859f800854bb3a9 was already merged. On e976d6870ae5681a05d3417f91eeb4bdd0d63788, ./verify full passed in 192,167 ms including 155 tooling tests. ./verify docker passed in 261,249 ms with 5 lifecycle, 7 deployment and 12 recovery tests. Concurrent elapsed time was 261,251 ms. Only this claimed ticket changed afterward.

### Integration

- Independent clean full and Docker CI passed. The scoped binding warning from Standards and the draft loss during concurrent archival from Spec were corrected. Final Standards, Spec and CodeRabbit reviews reported zero findings.
- Fast-forwarded feature/experiment-definitions to 1a021f5f978bd609353a26219ba29479cd236b7c. Review passed on both source and destination.

### Assembled feature CodeRabbit correction

A scoped update now changes archive status and increments the stored revision together only when status changes. Concurrent duplicate requests for each transition advance the revision once. HTTP tests reject older edits and individual deletion confirmations after both transitions and exercise editing with the current revision while archived. See ticket 03 for verification.

### Assembled feature CodeRabbit recheck

Archive now retains an open draft when another session has deleted the condition or control. Both Chromium sizes verified that the same-name replacement stayed active. See ticket 03 for the 404 reproduction and verification.
