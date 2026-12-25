# 02: Manage experiment definitions

**What to build:** Add models, conditions and evaluation variants from a control and see when its configuration is ready.

Blocked by: 01

Status: resolved

User stories: 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 27, 29

- [x] Allow distinct strategy settings, overlapping conditions and multiple evaluation standards. Give each entry a permanent identifier. Store metadata without automation logic.
- [x] Apply the same validation, privacy guidance and name matching as controls. Enforce uniqueness within control and type even under concurrent creation. Allow reuse across types and controls.
- [x] Update summaries and details with accurate counts and every missing active type. Ready requires at least one active entry of each type. Every active combination is available without registration. Do not imply that evidence is arriving.
- [x] Verify scope, concurrent conflicts and validation boundaries via HTTP. Exercise each creation flow, draft recovery and the transition to Ready after reload on desktop and mobile.

## Comments

Claimed on t3/manage-experiment-definitions at feature/experiment-definitions base 07c3e7642958d046ec667c60b2046c3a56a77857. Approved boundaries are HTTP/Inertia/JSON including concurrent writes, desktop and mobile Chromium, trial and Docker with private synthetic fixtures.

### Implementation and focused tests

- Confirmed ticket 01 resolved and ran ./setup --parallel successfully. Consulted the installed Laravel for Rust 0.4.0 docs and the pinned Go 4ed72a8 model and condition tickets.
- HTTP model creation first returned 404. Adding a strategy now persists its UUID and metadata, changes both views to Ready and allows a second strategy with different settings. Condition creation then failed with 404. The passing test reopens overlapping conditions and alternative standards alongside All and Default with distinct stable IDs.
- Invalid definition metadata initially redirected. All types now pass the same blank, normalized 100/101 character and 2,000/2,001 character description checks as controls. Reuse works across types and controls. Initial name collisions incorrectly succeeded and independent production-mode clients both got redirects. Shared Unicode spacing and ICU folding, per-table unique control/name keys and a check inside the SQLite write transaction now yield one success and one field error for competing clients. No synthetic markers appeared in diagnostics.
- The forward migration adds strategy models and extends existing definitions in place. Only All and Default could exist in the earlier schema, so their keys initialize existing rows. All current entries are active. Archiving belongs to a later ticket. Counts determine missing types and readiness without any combination records. A disposable fixture with both defaults removed confirms both missing types via the summary and detail HTTP responses.
- Chromium first failed to find the condition form. The shared metadata form now retains invalid drafts and gives privacy guidance. Both 1280×800 and 375×812 passed all three creation flows, incomplete and ready states, summary counts and reload. The detail page distinguishes configuration from incoming evidence.
- The Docker recovery suite initially accepted a backup without the strategy models table and rejected the older migration fixture. Recovery now checks the new table when its migration is present. The older fixture removes that migration and table together. Both tests passed in final verification.

### Verification and handoff

- Applied the forward migration to the isolated checkout after setup. Merging feature/experiment-definitions into this branch reported already up to date at 07c3e7642958d046ec667c60b2046c3a56a77857.
- Verified implementation 20e0ebb5d304c08e8c3faa362f31a7938220d0ae. Only this tracker entry changed afterward.
- ./verify full passed in 183.651 seconds including formatting, Clippy, 10 Rust tests, frontend type and lint checks, build, desktop and mobile Chromium and 155 tooling tests including trials.
- ./verify docker passed in 236.523 seconds including five lifecycle, six deployment and eleven recovery tests. Combined measured verification elapsed time was 420,195 ms.
- Status remains claimed pending coordinator CI and independent reviews. No review submission, integration, push or deployment.

### Standards corrections

- Verified feature/experiment-definitions at 07c3e7642958d046ec667c60b2046c3a56a77857 was already merged. The corrective implementation is 9ebb2d10e46e846b58b564c70389e4d33de8e107. Ticket 06 remains independent.
- Removed the temporary All and Default key defaults after backfill in the unshipped migration. Laravel for Rust 0.4.0 supports this through the schema builder's change operation on SQLite. Both model fields remain required and every create supplies its key.
- Shared display name preparation and folding across the three definition handlers. A shared action awaits the scoped collision check and typed insert inside one write transaction. Each resource retains its own validated fill struct, relation, error message and typed create operation.
- All eight focused controls HTTP tests passed, including scoped Unicode collisions and concurrent writes. No public behavior changed.
- A disposable Docker upgrade check passed in 229.892 seconds including build and cleanup. Two synthetic controls retained all four earlier definitions with their original identifiers, ownership and names. The keys were backfilled, both column defaults were absent and the unique indexes and foreign keys remained in place.
- ./verify full passed in 248.269 seconds including Rust and frontend checks, desktop and mobile Chromium and 155 tooling tests.
- ./verify docker passed in 281.708 seconds including five lifecycle, six deployment and eleven recovery tests. Combined elapsed time for the two verification suites was 529,977 ms.
- Only the ticket changed after verification of the implementation. Status remains claimed for coordinator handoff.

### Follow-up Standards corrections

- Moved the shared controls module into resources/js/components and updated both page imports. Control creation now calls metadata::prepare_name for the same display name and key handling.
- Verified 417ad4cc025c227190b96650a5fc4b8a24a503f6 with the feature tip 07c3e7642958d046ec667c60b2046c3a56a77857 already included.
- ./verify full passed in 161.315 seconds. ./verify docker passed in 475.127 seconds. Combined verification took 636,442 ms.
- Only this ticket changed afterward. Status remains claimed pending coordinator handoff and CI.

### Discovery integration and Standards correction

- Merged feature/experiment-definitions at a0ff476759f2222451f0506b3b6e2eaf018fb676 into the claimed branch. Verified merge commit 4f9c3aacb26b302af64f4e06972e20835bf12b06. The original ticket base remains 07c3e7642958d046ec667c60b2046c3a56a77857.
- Resolved the controls handler and module conflicts with both sets of routes intact. Recovery removes both migration records for the earlier schema fixture. Checked the automatic merges for model ownership, identifiers, archive state, concurrent creation and discovery token rotation.
- Removed duplicate whitespace normalization and Unicode folding. The management module now exposes only prepare_name to sibling handlers, using Control::display_name and Control::matching_key from discovery with the existing management length check. No public behavior changed. Retained validated field mapping, transactional creation, temporary backfill defaults and the shared React component location.
- ./verify full passed in 160.738 seconds, including 17 Rust tests (8 controls and 7 discovery), frontend checks and build, desktop and mobile Chromium and 155 tooling tests.
- ./verify docker passed in 380.500 seconds with 5 lifecycle, 7 deployment and 11 recovery tests. Combined verification took 541,238 ms.
- Only this ticket changed after verification. Status remains claimed for coordinator CI and independent reviews.

### Integration

- Independent clean full and Docker CI passed against a0ff476759f2222451f0506b3b6e2eaf018fb676. Standards reported two, two, one and zero findings across four rounds. Spec reported zero findings throughout. CodeRabbit reported zero findings.
- Fast-forwarded feature/experiment-definitions to 078fa34cb77b93c33f2a1a342621b3eb411db779. Review passed on the source and destination. No outstanding findings.
- The retirement guard retained the unregistered checkout.

### Assembled feature CodeRabbit transaction question

Cargo.lock pins the crates.io package laravel-rust-database 0.4.0. There is no manifest patch or replacement, and locked Cargo metadata for x86_64-unknown-linux-gnu resolves the installed registry source without a path override. In that crate, src/db/transaction.rs:109–110 awaits begin before invoking the callback. Line 180 awaits the begin lifecycle, lines 808–816 choose BEGIN IMMEDIATE for outer writable SQLite transactions and lines 845–846 execute and await it. The same guarantee appears in src/db/connection.rs:50. Thus the writer lock precedes name_taken.await. Commit 67285fc0c3186d7cea22325717423651c525b1ce clarifies that dependency in the source comment. Transaction logic is unchanged.

All three tests selected by `cargo test --locked --test controls concurrent_` passed. The duplicate creation HTTP cases for controls, models, conditions and variants produced one successful redirect and one 422 name error for equivalent names. Subsequent reads confirmed single creation.

### Assembled feature correction for concurrent deletion

Both independent reviews of d80d89adf9d0e72f2a85e05008c0207e1782b20d found that a missing definition left the control summary and deletion impact stale. The new two-session Chromium journey failed at the stale archive step on both 1280×800 and 375×812 after another session deleted the sole model without replacement.

A definition 404 now retires the row and reloads the current control through Inertia. The page keeps open drafts by identifier. A second 404 retires the parent and disables its actions. On both viewports, archive, save and confirmed delete now preserve the retired model draft and an open condition draft. Before navigation, dismissal leaves zero models, Incomplete, Missing a model, corrected deletion counts and a cleared confirmation requiring fresh review. Same-name replacements remain separate and unchanged.

Rebuilt production assets passed the focused browser journey. With TMPDIR=/var/tmp and CPUs 0–7, ./verify full passed 48 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests. ./verify docker passed 6 lifecycle, 7 deployment and 14 recovery tests.

### Assembled feature correction for adding to a deleted control

Standards identified a gap between route binding and taking the SQLite writer lock on 2d44e444a482f7973b2a60a121727281ca585993. A new HTTP regression uses a disposable migrated SQLite file outside the test rollback transaction. A writer waits for the request on another connection to read the control, then deletes it and creates a same-name replacement before releasing the lock. The first run returned 500 on a foreign key violation instead of 404.

All three stores now pass the bound identifier to the shared creation action. Inside the transaction, Control::find_or_fail checks that identifier before the name query or insert. The regression passed for models, conditions and evaluation variants. Repeating the request with the retired identifier also returned 404 and independent reads showed the replacement remained empty.

The two-session Chromium journey now submits an open Add condition draft after another session deletes and replaces the control. At 1280×800 and 375×812 the POST returned 404, both fields remained readable and read-only until dismissal, and the replacement stayed unchanged. With TMPDIR=/var/tmp and CPUs 0–7, ./verify full passed 49 Rust tests, frontend checks and production build, both Chromium sizes and 174 tooling tests. Production assets were rebuilt after tooling. ./verify docker passed 6 lifecycle, 7 deployment and 14 recovery tests.

### Assembled feature CodeRabbit recheck of validation and test isolation

Inspected installed laravel-rust-http 0.4.0. In http/middleware/input.rs, TrimStrings uses char::is_whitespace and empty strings become null. In validation/rules.rs, required checks filled. Decoded::is_filled rejects null, while validation/mod.rs blank alone trims only a narrower ASCII set. The default middleware therefore matters. The focused controls HTTP test passed on the existing handlers. U+2003 and U+00A0 submitted separately to create and edit a control, model, condition and evaluation variant produced 16 responses with status 422 and a required error on name. Valid input extraction rejects them before prepare_name. No application change was needed.

Restored src/testing.rs exactly from 2d44e44 with refresh_database on every Laravel test. The separate Tokio integration target boots one application per case in a fresh temporary directory and migrates a real SQLite file. It retains tempfile for automatic cleanup. The writer holds BEGIN IMMEDIATE until the HTTP connection reads the original control, then deletes and replaces it before allowing the waiting store to proceed. The test also retries the retired identifier and checks the replacement through Inertia. No production hooks or timing sleeps are involved.

With only the parent recheck from 227c774 temporarily removed, all three cases in cargo test --locked --test definition_concurrency returned 500 on a foreign key violation. Restoring that check made all three pass with 404 and empty replacements.

With TMPDIR=/var/tmp and CPUs 0–7, concurrent ./verify full and ./verify docker passed in 448,458 ms overall. Full took 262,552 ms including 52 Rust tests, frontend checks and build, Chromium at 1280×800 and 375×812 and 174 tooling tests. Rebuilt production assets after tooling. Docker passed 6 lifecycle, 7 deployment and 14 recovery tests.

### Operator decision on normalized blank names

The operator resolved the CodeRabbit question by requesting an explicit empty-name guard after normalization and mixed whitespace coverage while preserving current behavior. Commit e2c135585161e97152b9957e73d8d2cf15b7133e rejects an empty display name with a required error on name before counting characters or computing the matching key.

Before the guard, the expanded HTTP test passed with default middleware. U+2003, U+00A0, U+00A0 followed by a tab and U+2003 followed by U+00A0 each returned 422 with a required error on name for creation and editing of controls, models, conditions and evaluation variants (32 requests). Temporarily excluding name from TrimStrings in the test application produced a 302 on the first request before the guard. With the guard, all 32 passed under that same exclusion. Restored the test application unchanged and all 19 controls tests passed.

With TMPDIR=/var/tmp and CPUs 0–7, concurrent verification passed on that commit. ./verify full took 261,170 ms including 52 Rust tests, frontend checks and build, desktop and mobile Chromium and 174 tooling tests. Rebuilt production assets after tooling. ./verify docker took 450,569 ms including 6 lifecycle, 7 deployment and 14 recovery tests. Only this comment changed afterward.
