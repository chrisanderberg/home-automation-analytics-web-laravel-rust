# 10: Safely delete individual definitions

**What to build:** Remove an eligible model, condition or evaluation variant after confirming permanent identifier retirement.

Blocked by: 09

Status: resolved

Base: feature/experiment-definitions b3c3fddb63e58e1d021f91b2c0f746358b4bb875

Branch: t3/delete-experiment-definition

User stories: 10, 11, 16, 23, 24, 25, 26, 29

- [x] Allow cancellation without changes. Disable protected deletion with an explanation. Treat archived entries, All and Default like any other definition.
- [x] Atomically enforce ownership, confirmation, current identity, name freshness and evidence checks on direct requests. Require fresh confirmation after a rename. Reject evidence arriving after the dialog opened.
- [x] Retire the identifier, release the name and update counts and missing types. Never recreate removed defaults or reuse a deleted identifier.
- [x] Test stale, unauthorized-scope, unconfirmed, protected and cleared cases over HTTP. Exercise cancellation, rejection, confirmation and reload on desktop and mobile.

## Comments

- Verified the requested base and resolved dependency 09. Claimed in 897bc02 before coding. Ran ./setup --parallel and consulted the installed Laravel Rust 0.4.0 docs.
- cargo test --test controls deleting_definitions first returned 405. Scoped DELETE routes made the lifecycle case pass for all three types, including archived All, missing defaults, readiness, name reuse and replacement identity. The next test exposed an unconfirmed redirect instead of 422. Requiring explicit confirmation, the same ID and a revision on the owned deletion made both pass. A simultaneous rename and delete test also passed. The metadata revision requires fresh confirmation after description corrections as well as renames.
- cargo test --test controls shared_definitions initially returned 500 instead of 422 on late evidence. The SQLite write transaction now checks current evidence, removes only matching zero totals and rolls back if the scoped revision no longer matches. HTTP reads verify archived protection and sibling evidence after clearing and deleting the model. All 21 controls tests passed in full verification.
- ./verify focused browser welcome failed at late evidence before the dialog existed. Passed at 1280×800 and 375×812 with private synthetic totals, disabled protected deletion, Escape and touch cancellation, focus restoration, another browser renaming the target, renewed confirmation and reload.
- Merging feature/experiment-definitions reported already up to date. Verified 074f2b9268e97e0666adada187c928c5b64dd60a. ./verify full passed in 431,521 ms with 30 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. ./verify docker passed in 762,560 ms with 5 lifecycle, 7 deployment and 13 recovery tests. Runs overlapped. Only this tracker changed afterward. Coordinator CI, reviews and integration remain pending.

### Correction after Standards and Spec findings

- Spec found that hiding archived definitions unmounted the deletion form after another browser renamed and archived the target. The updated welcome journey failed at the missing stale rejection at 1280×800 and 375×812 before the fix. The row now stays visible during confirmation, submission and error display. With the filter still unchecked, the original dialog closes and the operator must open a new confirmation for the renamed entry. ./verify focused browser welcome passed both sizes and verified removal after reload.
- Standards identified missing scope coverage, missing validation field assertions and duplicated confirmation logic. All three DELETE routes now have cross-control 404 tests that compare the owner's definitions before and after. Invalid submissions check confirmed, id or revision and leave conditions intact. DeleteDefinition::confirms centralizes explicit confirmation and identifier matching. cargo test --test controls deleting_definitions passed all three tests after refactoring.
- Merging feature/experiment-definitions reported already up to date. Verified 1202e4304650744993d8f3d965ce0341ad9d1c94. ./verify full passed in 461,941 ms with 31 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. ./verify docker passed in 835,995 ms with 5 lifecycle, 7 deployment and 13 recovery tests. Overlapping final verification spanned 835,995 ms. Only this ticket changed afterward. Coordinator rechecks remain pending.

### Standards naming correction

- Renamed DeleteDefinition::confirms to is_confirmed_for in the predicate and all three handlers. Confirmation logic is unchanged. Merging feature/experiment-definitions reported already up to date. Verified c58a1be81734e3854e40daf20c4589ae392a6f43 with separate short temporary paths. ./verify full passed in 270,457 ms and ./verify docker passed in 736,508 ms. Parallel verification spanned 736,510 ms. Only this ticket changed afterward.

### Feature branch merge and verification

- Merged feature/experiment-definitions at 48519f03d1d38da235b24ccbfb90b3032e9c7085 into the ticket branch. Resolved the browser fixture conflict by opening the confirmation before inserting synthetic evidence through the validated SQLite path with a 3-second busy timeout. Retained trial and comparison journeys, protected deletion and fresh confirmation after concurrent rename and archive. No new behavior was introduced.
- Verified 4258512cb2d778e101ac3d1c76375541c6a3c098 with TMPDIR=/var/tmp and taskset -c 0-7. ./verify full passed in 385,596 ms with 36 Rust tests, frontend checks and build, both Chromium sizes and 162 tooling tests. ./verify docker passed in 760,493 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Parallel verification spanned 760,493 ms. Only this ticket changed afterward.

### CodeRabbit correction for populated trial retries

- A launcher test simulated a failed initialization marker write after SQLite committed the examples. It reproduced the incorrect migration and setup guidance. The population handler now catches OSError alongside sqlite3.Error. The test passed with sanitized storage guidance and exactly one of each example on retry.
- The feature tip 48519f03 was already merged. With TMPDIR=/var/tmp and taskset -c 0-7, ./verify full passed in 353,705 ms including 163 tooling tests. ./verify docker passed in 417,636 ms. Parallel verification spanned 417,636 ms.

### Refresh after ticket 08

- Merged feature/experiment-definitions b6af418a2bb7fd39838c8377066528dbff6a075e without conflicts. The marker retry correction and its regression test from 223ff17 remain unchanged.
- Verified a4d295148e12f6582f3e8be2700ea8e17e195e2a with TMPDIR=/var/tmp and taskset -c 0-7. ./verify full passed in 324,444 ms with 44 Rust tests, frontend checks and build, both Chromium sizes and 163 tooling tests. ./verify docker passed in 468,408 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Parallel verification spanned 468,408 ms. Only this ticket changed afterward.

### Standards correction after ticket 08

- Spec review was clean. Standards found that the OpenAPI test predicate lacked the prefix required by writing-laravel-rust-apps line 40. Renamed `matches_schema` to `is_valid_against_schema` at its definition and three calls without changing behavior.
- Confirmed feature tip b6af418a2bb7fd39838c8377066528dbff6a075e was already incorporated. With TMPDIR=/var/tmp and taskset -c 0-7, `cargo test --test discovery openapi` passed all 8 focused tests. `./verify full` passed in 194 seconds and `./verify docker` passed in 267 seconds. Sequential verification spanned 461 seconds, or 463 seconds including focused tests.

### Integration

- Independent clean full and Docker CI passed. The trial initialization retry fix and OpenAPI predicate rename addressed the earlier findings. Final Standards, Spec and CodeRabbit reviews reported zero findings.
- The integration guard verified CI and review evidence, fast-forwarded feature/experiment-definitions to f48636a378c10fc0e9d07f224689b191a7047a5f and verified review again on the destination. It retained the unregistered source worktree.

### Assembled feature correction

A second browser deleted and recreated All. The original browser retained the draft after a 404 on save and, in a separate case, after archiving the control refreshed the definitions. Both desktop and mobile journeys checked dismissal and reloaded the replacement to verify its metadata. See ticket 03 for verification.

### Assembled feature CodeRabbit correction

The HTTP regression checks that each model, condition and evaluation variant requires fresh deletion confirmation after archive and after restore, even with the same name and identifier. Confirming the latest revision still permits eligible archived deletion. See ticket 03 for verification.

### Assembled feature CodeRabbit recheck

After another session deleted and recreated All, confirming deletion of the original returned 404. Both Chromium sizes verified the dialog disappeared, the draft remained available for copying and dismissal, and the replacement survived. See ticket 03 for verification.
