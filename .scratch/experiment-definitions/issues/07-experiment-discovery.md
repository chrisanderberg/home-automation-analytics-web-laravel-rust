# 07: Discover definitions and experiments

**What to build:** Resolve one definition precisely or retrieve a control and its complete experiment in a single authenticated request.

Blocked by: 02, 04, 06

Status: resolved

User stories: 31, 32, 33, 34, 35, 36

- [x] Resolve by control identifier, type and normalized name. Never substitute a similarly named entry from another scope. Distinguish a missing result from an archived entry and return parent suspension independently.
- [x] Resolve an experiment by control name, returning identifiers, display names and independent archive states for the control and all three groups, including empty groups and archived entries.
- [x] Apply the v1 discovery authentication and privacy rules before lookup. Keep names out of URLs and exclude evidence, descriptions and write operations.
- [x] Verify via HTTP with synthetic missing, mismatched, malformed, archived and reused names. Confirm current-holder lookup and stable identifiers using equivalent synthetic scenarios from Go.

## Comments

Claimed on t3/experiment-discovery at feature/experiment-definitions base 2a79cc87bb7f32147d17917021533232dc549d3e. Approved HTTP/JSON tests cover lookup scope, privacy, lifecycle and response shape. Browser rendering is outside this API change.

### Implementation and verification

- Verified the assigned base and ran `./setup --parallel` successfully. HTTP requests to the new routes first returned 404 instead of 401/503. Both POST lookups now use the existing authenticated v1 group, with authentication preceding input handling.
- Definition lookup first returned 400 for valid scoped input. Matching by the parent relationship, exact kind and normalized name now returns the current identity with separate archived and control_archived flags. Whole experiment lookup initially returned only the control. It now includes control, models, conditions and variants, including empty arrays and archived entries. Each multi-query read uses one transaction for consistency. Explicit projections omit descriptions, revisions, evidence and internal keys.
- Invalid kind initially returned 404 for an absent parent. Padded kinds and compact or padded UUIDs also reached lookup. The shared original-object check and Laravel 0.4.0 typed validation now reject malformed references before lookup. A custom field deserializer was unsupported by Validate, so the original UUID length is checked before framework trimming. All 11 discovery tests passed, including exact responses, mismatched scope, names reused after browser edits and stable identifiers.
- Compared synthetic cases with Go 4ed72a8 tests/feature/discovery_test.go. Preserved control_id, kind (model, condition, evaluation_variant), name and control_archived. The README records the v1 decision to return 400 invalid_lookup for malformed references, 404 definition_not_found for valid absent or mismatched scopes and 404 control_not_found for missing experiment names. OpenAPI remains with 08.
- Merging feature/experiment-definitions reported already up to date at 2a79cc87bb7f32147d17917021533232dc549d3e. Verified 61dd54950adcbedb6bf836251f99b2e43454811c in parallel. `./verify full` passed in 360731 ms including formatting, Clippy, 29 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. `./verify docker` passed in 562970 ms with 5 lifecycle, 7 deployment and 12 recovery tests. Ticket remains claimed pending coordinator CI and independent reviews.

### Corrective verification for SQLite discovery reads

- Reproduced both timeouts at the approved HTTP boundary. The disposable production fixture held an uncommitted control archive change while authenticated definition and experiment requests each hit the three-second client timeout. The focused deployment test failed in 6.719 s.
- Replaced the write-reserving transactions with one bound statement per lookup. Definition discovery joins its selected group to the control. Experiment discovery combines the parent and three groups with UNION ALL, preserving one snapshot without multiplying sibling rows. No write paths changed.
- Both requests returned 200 and the committed control state while the writer remained open. The focused deployment test passed in 0.810 s and again in 3.372 s after typed group decoding. All 11 Rust discovery tests passed.
- Merging feature/experiment-definitions reported already up to date at 2a79cc87bb7f32147d17917021533232dc549d3e. Verified 14e7ce669b815e962ce751a1e8216e53e024af21 in parallel. `./verify full` passed in 213143 ms with 29 Rust tests, both Chromium sizes and 155 tooling tests. `./verify docker` passed in 502152 ms with 5 lifecycle, 7 deployment and 12 recovery tests. Combined elapsed time was 502153 ms. Ticket remains claimed for coordinator follow-up.

### Verification with ticket 09 integrated

- Merged feature/experiment-definitions at b3c3fddb63e58e1d021f91b2c0f746358b4bb875 into t3/experiment-discovery at 233142ae59a3a824043e2351ded6ff36c5709263 without conflicts. Both single-statement discovery reads and the HTTP concurrency test remain unchanged.
- The new HTTP test first failed on control.hasEvidence being false without totals. After seeding all four positive synthetic totals, management showed evidence for the control and all three definitions. Exact JSON assertions for each definition kind and the complete experiment confirmed that no evidence flags or totals appeared. All 12 discovery tests passed.
- Verified e4b05ff3273b89b05a542dc9ec21373da8743bd1 in parallel. `./verify full` passed in 480277 ms with 32 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. `./verify docker` passed in 873036 ms with 5 lifecycle, 7 deployment and 13 recovery tests. Both lookups returned committed state during an open write. Combined verification took 873042 ms. Ticket remains claimed for coordinator follow-up.

### Evidence preservation recheck

- The Rust HTTP test now exercises both positive durations and both positive transition counts together before and after archiving and correcting the control and all three definitions. It retains each single-counter case, the cleared combination and unrelated entries.
- The disposable Compose recovery test checks two integrity-verified `./backup` snapshots around the eight HTTP requests. Both must contain the original control and definition identifiers, ownership and exactly one combination with 1200 and 3400 ms and 5 and 7 transitions. The snapshots also confirm the names and independent archive states. Only fixture setup writes synthetic rows directly.
- A temporary fixture trigger cleared the count toward acceptable on a condition update. The after-snapshot assertion failed with 0 instead of 5 while the other three totals remained positive. Removed the trigger and the focused recovery test passed in 50.043 s.
- Feature tip b3c3fddb63e58e1d021f91b2c0f746358b4bb875 was already incorporated. On cee6ea346967dcf3523c23745afd3fd960780d1c, `./verify docker` passed 5 lifecycle, 7 deployment and 14 recovery tests in 775788 ms, including discovery during an open write. No discovery or production code changed.
- The first full run hit the shared temporary filesystem quota in two tooling tests. A checkout-local temporary directory retry failed during nested Vite fixture setup. The unchanged default `./verify full` then passed in 326641 ms with 32 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. The two successful runs took 1102429 ms combined. Ticket remains claimed for coordinator follow-up.

### Verification after ticket 12

- Merged feature/experiment-definitions at 33db91a08188399f35ac6e584b982082a9ce8a02 into t3/experiment-discovery without conflicts. The updated ticket comparison target includes the resolved operator trials.
- On c6fb20d1e88147de3dfce438d213c990c6469b54, `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` passed in 237803 ms with 32 Rust tests and 157 tooling tests. `./verify docker` passed 5 lifecycle, 7 deployment and 14 recovery tests in 318032 ms. Parallel verification spanned 318032 ms. Ticket remains claimed for coordinator follow-up.

### CodeRabbit corrections after ticket 12

- Confirmed feature tip 33db91a08188399f35ac6e584b982082a9ce8a02 is already an ancestor of 7a30b5e. Kept the protected definition read in one SQLite statement. All three identifiers are required on every combination, so a typed `db::FromRow` projection with `select_as` fills the three sets directly. This removes the tagged union, string decoding and panic while retaining a single snapshot. The evidence tests cover shared identifiers and cleared combinations.
- Extended the authenticated definition HTTP test. Broken JSON, null, duplicate fields and a complete form must return 400 with exactly `invalid_lookup`. A 100-character Unicode name reaches lookup and returns 404 with `definition_not_found` for the absent reference. The 101-character case remains invalid. The focused test passed against the existing handler.
- Reproduced contention with a temporary local probe that held a separate SQLite BEGIN IMMEDIATE transaction for 350 ms just before the disposable Chromium fixture insert. The desktop journey failed at that step before the change and passed under the same lock with a 3000 ms busy timeout. A five-second lock still failed at the fixture step, with no database details printed. The timeout applies only to the fixture connection.
- A runner regression test failed in all three cases before validation because navigation started with a missing argument, nonexistent path or directory. It now passes. Controls require an existing regular file before launching Chromium and report a fixed diagnostic without echoing the path. Hosted welcome and trial scenarios bypass this requirement.
- Full verification passed 32 Rust tests, frontend checks and build, both Chromium sizes and 158 tooling tests. Docker passed 5 lifecycle, 7 deployment and 14 recovery tests. Approximate durations were 225059 ms and 427349 ms in parallel, spanning 427846 ms. Measured from launch to each log's final successful result because the timing wrapper used a read-only zsh variable after the commands completed. Ticket remains claimed for coordinator follow-up.

### Standards correction for protected definitions

- Spec was clean. Standards found that decoding every protected combination into a vector reintroduced ticket 09's memory issue. Restored the SQLite UNION from 7a30b5e. One statement reads a single snapshot and returns one row per distinct (kind, identifier), bounding the result by the number of definitions. A typed Group field in db::FromRow keeps the match exhaustive without a panic branch.
- All three HTTP tests passed before and after with `cargo test --test controls --test discovery evidence`. They cover protection and clearing, shared definitions and discovery privacy. The warning concerned memory use, so no HTTP behavior changed.
- Confirmed feature tip 33db91a08188399f35ac6e584b982082a9ce8a02 was already incorporated. `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` passed in 220428 ms with 32 Rust tests, frontend checks and build, both Chromium sizes and 158 tooling tests. `./verify docker` passed in 441765 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Parallel verification spanned 441765 ms. Ticket remains claimed.

### CodeRabbit corrections for merged trial scenarios

- On desktop and mobile, Chromium now waits for Save model and checks that Name is Timer before checking that the correction warning is absent.
- Reproduced an interrupted first launch by leaving an empty trial directory. The launcher refused the requested scenario before the fix. Under the trial lock it now permits initialization of an empty directory. The focused launcher tests passed for retry, refusal to change an established scenario or lighting trial, refusal with an unmarked hidden file, and both Chromium sizes.
- Confirmed feature tip 33db91a08188399f35ac6e584b982082a9ce8a02 was incorporated. `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` passed in 208605 ms with 32 Rust tests, frontend checks and build, Chromium and 160 tooling tests. `./verify docker` passed in 281012 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Parallel verification spanned 281012 ms. Ticket remains claimed.

### CodeRabbit correction for unsupported browser widths

- With a valid loopback URL and existing disposable file, the Node runner returned success for width 1024 on both controls and the empty trial. Both regression cases now pass. An empty viewport selection fails before Chromium launches with a fixed diagnostic. Omitted width still selects both sizes.
- Confirmed feature tip 33db91a08188399f35ac6e584b982082a9ce8a02 was incorporated. `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` passed in 211562 ms with 32 Rust tests, frontend checks and build, both Chromium sizes and 161 tooling tests. `./verify docker` passed in 294311 ms. Parallel verification spanned 294311 ms. Ticket remains claimed.

### CodeRabbit correction for interrupted trial resets

- The launcher regression first showed Evening lighting after SIGTERM removed an empty trial's directory during reset. Reset now retains the scenario and port in place under the trial lock. A pending reset marker survives until cleanup finishes so startup repeats interrupted cleanup before migration and seeding.
- `./verify focused tooling interrupted_reset` passed in 7.313 s. For empty and populated trials, SIGTERM after database removal followed by implicit restart and SIGTERM before removal followed by explicit retry restored the original URL and initial browser state. A separate Fixed time trial stayed available.
- Confirmed feature tip 33db91a08188399f35ac6e584b982082a9ce8a02 was incorporated. `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` passed in 190657 ms with 32 Rust tests, frontend checks and build, both Chromium sizes and 162 tooling tests. Docker first encountered an npm network failure, then a timeout waiting for the invalid-key container to retry. Unchanged `./verify docker` passed in 268083 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Verification including retries spanned 676674 ms. Ticket remains claimed.

### Integration

- Independent clean CI passed full and Docker checks. Earlier findings were resolved. Final Standards, Spec and CodeRabbit reviews reported zero findings.
- The integration guard verified CI and review evidence before fast-forwarding feature/experiment-definitions to c1688028a17c06f70fd9635760ee508f45065a9f. Review passed again on the destination. The guard retained the unregistered source worktree.
