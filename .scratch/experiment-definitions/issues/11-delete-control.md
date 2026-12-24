# 11: Safely delete controls

**What to build:** Review the full impact of control deletion and confirm by typing the control name.

Blocked by: 09

Status: claimed

Base: feature/experiment-definitions b3c3fddb63e58e1d021f91b2c0f746358b4bb875

Branch: t3/delete-control

User stories: 16, 23, 24, 25, 26, 29

- [x] Show counts for each definition type including archived entries and explain permanent identifier retirement. Allow cancellation. Disable protected deletion and explain why.
- [x] Require the typed name and current confirmation on the server. Refresh impact and require reconfirmation after a rename or change of owned definitions, including replacements with identical counts.
- [x] Check current evidence and confirmation atomically with deleting the control and all owned definitions. Reject stale, partial and direct bypass attempts without changes. Preserve unrelated entries and retire every removed identifier.
- [x] Exercise intervening changes, late evidence, cleared totals and name reuse with HTTP requests and private fixtures. Check cancel, incorrect input, refreshed impact and successful deletion on desktop and mobile.

## Comments

### Implementation and verification

- Confirmed ticket 09 resolved and claimed at 1131600 before coding. Ran ./setup --parallel and consulted the installed Laravel Rust 0.4.0 guides. Merging feature/experiment-definitions reported already up to date at the assigned base.
- ./verify focused rust control_deletion first failed on missing impact, then passed for missing, partial, incorrect and cross-control confirmation, successful deletion and name reuse with new identifiers. The next test exposed a stale addition accepted with 302. The impact now covers the parent and each displayed or archived definition by type, ID, revision and archive state. Renames, additions and same-count replacement require fresh review. Metadata revisions also invalidate confirmation after description corrections.
- Late private evidence initially caused a foreign key error. The transaction now reloads the control and its collection, validates impact and typed name, rejects current evidence, removes scoped zero totals, then deletes owned definitions and their control. All three focused HTTP tests passed, including cleared archived totals, simultaneous confirmations with one winner, and preservation of another archived experiment with evidence.
- ./verify focused browser welcome failed at the missing protected delete action. Both Chromium sizes passed after the inline confirmation was added. The journey checks protection, counts including a hidden archived condition, retirement warning, incorrect input, cancellation, a second browser adding a model, refreshed counts, cleared confirmation, successful retyping and reload.
- Verified 50d13d45873ff2aa6eac116860579ffc152d250a. ./verify full passed in 269,285 ms with 30 Rust tests, frontend checks and build, desktop and mobile Chromium and 155 tooling tests. ./verify docker passed in 883,575 ms with 5 lifecycle, 7 deployment and 13 recovery tests. Runs overlapped completely for the duration of full verification. Only this ticket changed afterward. Coordinator CI, reviews and integration remain pending.
