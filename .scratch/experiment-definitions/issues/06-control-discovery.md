# 06: Authenticated control discovery

**What to build:** Let authenticated integrations list all controls and resolve a name to its current holder through read-only v1 discovery.

Blocked by: 01

Status: resolved

User stories: 30, 31, 34, 35, 36

- [x] List only identifiers, display names and archive states, including archived controls. Use the same normalized name matching as management. Keep names out of URLs and distinguish missing from archived matches.
- [x] Use one installation-wide ANALYTICS_API_TOKEN without a default. Missing or shorter than 32 characters permits startup but disables discovery with 503. Reject missing, invalid or ambiguous credentials with 401 and a bearer challenge before lookup when configured.
- [x] Keep browser management independent and the framework version endpoint separate. Document generation and restart-based rotation. Keep credentials out of URLs, browser code, logs, stored application data and version control.
- [x] Test actual HTTP responses for empty and populated collections, archived fixtures, malformed input, unknown names, authentication precedence and rotation. Old credentials stop working and identifiers survive.

## Comments

Claimed on t3/control-discovery at feature/experiment-definitions base 07c3e7642958d046ec667c60b2046c3a56a77857. Approved boundaries include HTTP/JSON for discovery, Inertia for browser independence and trial/Docker for operational compatibility with private synthetic fixtures.

### Implementation and focused verification

- Disabled configuration tests first received 404. Both routes now return 503 for absent or short configuration. Configured requests initially returned 200 without credentials. Shared v1 middleware now challenges before reading the body, rejects multiple authorization fields and combined credentials, and uses constant-time comparison. Browser management and the framework version route remain independent.
- The populated collection initially returned an empty array. GET /api/v1/controls now projects only id, name and archived. Migration 2026_12_24_000006_add_control_archive_state adds a false default for existing and new controls. Ticket 04 owns lifecycle changes. The earlier-schema recovery fixture omits this migration along with the controls table.
- Archived lookup first returned the collection. POST /api/v1/controls/lookup now returns the individual identity, including archived matches, or 404 for an unknown name. Shared whitespace normalization and ICU folding resolve the current holder after a private synthetic rename and reuse. No writes or definition discovery routes were added.
- Malformed JSON initially returned framework parser details. Invalid lookup requests now receive a generic 400. The handler reads the original JSON object to reject duplicate names, extra fields and non-string input. Tests include blank, 100- and 101-character names.
- The production-mode restart test first returned 503 because Compose omitted the variable. Compose now passes the optional token through. The test runs the production entrypoint locally with Compose settings and private file-backed SQLite, verifying duplicate header rejection, old credential rejection, retained identity and private diagnostics across restart. README covers secure generation and rotation. Complete contract verification belongs to 08.

### Verification and handoff

- ./setup --parallel passed. All six focused discovery HTTP tests and the focused deployment rotation test passed. Merging feature/experiment-definitions before verification reported already up to date at the original base.
- Verified implementation f092f8bb514f4e1515d73b3edacb3bc2dbbe4e42. ./verify full passed in 300622 ms with 12 Rust tests, formatting, Clippy, frontend checks and build, desktop and mobile Chromium and 155 tooling tests.
- ./verify docker passed in 503489 ms with 5 lifecycle, 7 deployment and 10 recovery tests. Verification ran concurrently with full. Ticket remains claimed for coordinator CI and independent reviews.

### Standards corrections

- Moved identity below the public handlers. Lookup now uses Laravel 0.4.0 typed input and request.validate with required and max_length(100) after shared whitespace normalization. Validation failures retain the generic 400 response.
- The new HTTP regression passed before refactoring and after it. Query fields cannot supply a missing name or override a normalized 100-character body name. Added a single-element array to malformed cases. With typed validation alone the malformed-input test received 404 instead of 400. A raw object shape check now rejects duplicate and extra keys while ignoring field values for Laravel to bind and validate. All seven discovery HTTP tests passed.
- Merging feature/experiment-definitions reported already up to date at 07c3e7642958d046ec667c60b2046c3a56a77857. Verified 58fed1cbc215b507207919e2ab6ffeffb927faa5 with concurrent runs. ./verify full passed in about 189 seconds including 13 Rust tests, formatting, Clippy, frontend checks and build, both Chromium sizes and 155 tooling tests. ./verify docker passed in about 482 seconds with 5 lifecycle, 7 deployment and 10 recovery tests. Ticket remains claimed for coordinator CI and independent reviews.

### Rotation restart cleanup

- A focused synthetic SIGINT check interrupted launch immediately after spawning the child. Cleanup skipped stop before the fix and called it once afterward. Deployment.launch now defers interrupts through cleanup registration on both initial launch and rotation restart. Only the test harness changed.
- Merging feature/experiment-definitions reported already up to date at 07c3e7642958d046ec667c60b2046c3a56a77857. Verified 192accf83624da006434f4bf183c07f422fdff13 with concurrent runs. ./verify full passed in 189853 ms with formatting, Clippy, 13 Rust tests, frontend checks and build, browser checks and 155 tooling tests. ./verify docker passed in 251482 ms with 5 lifecycle, 7 deployment (including discovery rotation) and 10 recovery tests. Ticket remains claimed for coordinator CI and independent reviews.

### Integration

- Independent clean CI passed both full and Docker checks. Standards review found two issues in the first round and a restart cleanup warning in the second. All three were corrected and the final round was clean. Spec review found no issues in any round. CodeRabbit reported zero findings.
- Integrated 722017dc61c5a5a9299a74402677a9592786c3f3 into feature/experiment-definitions by fast-forward. CI and review evidence passed before integration and review passed again on the destination. The retirement guard retained the unregistered worktree.
