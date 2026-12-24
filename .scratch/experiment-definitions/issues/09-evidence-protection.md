# 09: Evidence-aware lifecycle protection

**What to build:** Show which controls and definitions have evidence and guide operators through safe metadata corrections.

Blocked by: 03, 04

Status: resolved

Base: feature/experiment-definitions 2a79cc87bb7f32147d17917021533232dc549d3e

Branch: t3/protect-experiment-evidence

User stories: 19, 20, 21, 22, 23, 24, 29

- [x] Use minimal persistent aggregate totals per combination. Any positive duration or transition count in either direction protects the affected model, condition, evaluation variant and control, including archived combinations.
- [x] Show why protected entries cannot be deleted and offer archiving where applicable. Allow corrections with a warning that changes in meaning require a new definition. Preserve evidence across edits and archive transitions.
- [x] Absent or entirely zero totals permit revision and remove protection. Unrelated entries remain unaffected. Do not add submission, reset or public fixture endpoints.
- [x] Verify every aggregate field, cleared totals, scope and archival through HTTP with private synthetic fixtures. Exercise protection and correction warnings on desktop and mobile.

## Comments

### Implementation and verification

- Verified the assigned feature base and resolved dependencies 03 and 04. Claimed in 73431d6 before implementation. Ran ./setup --parallel and used the installed Laravel Rust 0.4.0 guides. Merging feature/experiment-definitions before final verification reported already up to date.
- Migration 000009 stores four nonnegative whole totals per combination. Composite foreign keys enforce common ownership. SQLite derives has_evidence virtually, including for archived combinations. Only management receives the per-entry flag. Discovery remains unchanged. Future deletion work must remove eligible zero rows in the same transaction as their owners. No deletion workflow, submission, reset or fixture endpoint was added.
- ./verify focused rust evidence_protects failed on missing control.hasEvidence (37,758 ms including build wait). A dynamic SQL index name failed compilation (1,013 ms). Used fixed index statements for reproducible upgrades. The focused test passed (5,156 ms) and passed again with explicit absent totals and post-clear revision checks (3,755 ms). Private fixtures isolate each positive field, siblings and a second control, then clear all four totals. HTTP reads confirm protection after archiving and correcting the parent and all three members.
- ./verify focused browser welcome failed at protection (6,980 ms), then passed (19,044 ms) at 1280×800 and 375×812. Only the disposable local runner supplies a SQLite fixture path. Both journeys check the summary, active and archived protection explanations and warnings during corrections, then restore the entries.
- Recovery.test_backup_rejects_missing_totals failed because backup accepted the missing table (164,091 ms). Added the required table to the recovery baseline and removed the new table, indexes and migration from the two historical fixtures. Strict migration prefix checks remain intact. All recovery tests passed in the Docker run.
- Verified ef04a15f1dc512eafc3baab7f81644e42bce8b60. ./verify full passed in 347,704 ms with 26 Rust tests, frontend checks and build, both Chromium sizes and 155 tooling tests. ./verify docker passed in 454,171 ms with 5 lifecycle, 7 deployment and 13 recovery tests. These runs overlapped. Only this claimed ticket changed afterward. Coordinator CI, reviews and integration remain pending.

### Standards correction

- Spec review was clean. Standards flagged loading every protected combination into Rust. The management detail query now binds the control ID in one SQLite UNION and returns each protected (definition type, identifier) once. Archived combinations remain eligible. No deletion or endpoint changes.
- Added an HTTP case with two models sharing a condition and variant. Clearing one combination releases only its model. Both tests passed with ./verify focused rust evidence before (1,790 ms) and after (4,464 ms) the refactor. The warning concerned result size, so the existing behavior already passed.
- Merging feature/experiment-definitions reported already up to date at 2a79cc87bb7f32147d17917021533232dc549d3e. Verified ae00875bd43a10a22222ba23001ca5fcd0f98987. ./verify full passed in 245,916 ms (27 Rust tests, frontend checks and build, desktop and mobile Chromium, 155 tooling tests). ./verify docker passed in 542,018 ms (5 lifecycle, 7 deployment, 13 recovery). Runs overlapped. Only this ticket changed afterward. Coordinator re-review and integration remain pending.

### Integration

- Independent full and Docker CI passed. Standards cleared the result-size warning after correction. Spec and CodeRabbit reported zero findings.
- Fast-forwarded feature/experiment-definitions to 364ef6648bc9e1871aa94e11ee076dc008f242e1. Ticket review passed on the source and again on the destination before this tracker update. The retirement guard retained the unregistered checkout.
