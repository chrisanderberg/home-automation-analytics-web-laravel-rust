# 11: Safely delete controls

**What to build:** Review the full impact of control deletion and confirm by typing the control name.

Blocked by: 09

Status: resolved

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

### Standards correction

- Spec review passed. Addressed the Standards finding on eabe409e6902aaa840ef0a5bcb231c607cf76d5c. Each rejected deletion now asserts the expected validation fields alongside HTTP 422. The focused test failed with a deliberately incorrect impact expectation for the mistyped name and passed with name. All prior checks remain.
- Merging feature/experiment-definitions reported already up to date at b3c3fddb. With TMPDIR=/var/tmp, ./verify docker passed all 25 tests in 579,305 ms. During Docker verification, full and focused Chromium runs failed at inspecting defaults after reload. The next full run passed both browser sizes but reported one tooling failure whose name was not captured. Without further edits, ./verify full passed in 222,998 ms including both Chromium sizes and 155 tooling tests. Only this tracker changed afterward. Standards recheck pending.

### Refresh against d2043e7a

- Prior Standards recheck and Spec review cleared before refresh. Merged feature/experiment-definitions d2043e7aeab532e24dd31d29fbf9d3073c58b87f into d532068f. Checked automatic merges and retained both deletion flows, archived counts, protection and concurrent rename/archive rejection. Kept the disposable SQLite path validation and busy timeout. Scoped the control retirement warning to its form so hidden definition dialogs cannot match.
- Replaced direct SQL removal in the same-count replacement test with a confirmed model DELETE and asserted its redirect. All three focused control_deletion HTTP tests passed.
- Used TMPDIR=/var/tmp and taskset -c 0-7. The first ./verify full stopped at formatting. After formatting the browser locator, ./verify full passed in 239,096 ms with 47 Rust tests, frontend checks and build, both Chromium sizes and 163 tooling tests. ./verify docker passed in 463,370 ms with 5 lifecycle, 7 deployment and 14 recovery tests, overlapping both full runs. Only browser test formatting changed during Docker verification. Ticket CI follows the merge commit.

### CodeRabbit correction for evidence during definition deletion

- With the confirmation open, the synthetic late-evidence journey failed at 1280×800 and 375×812 because the dialog closed on rejection. Ran mobile first separately since the runner stops at the first failure. Both sizes passed after the dialog kept confirmation errors visible and disabled confirmation on refreshed evidence. The test waits for Cancel to become actionable before checking disabled confirmation and for the dialog notice to unmount before counting notices. Rename and archive conflicts still close the dialog and require fresh confirmation. Both deletion flows passed.
- Confirmed feature/experiment-definitions d2043e7aeab532e24dd31d29fbf9d3073c58b87f was already incorporated. With TMPDIR=/var/tmp and taskset -c 0-7, the first ./verify full stopped at browser test formatting. Removed an unrelated duplicate test wait and formatted the test while Docker ran. ./verify full then passed in 218,633 ms with 47 Rust tests, frontend checks and build, both Chromium sizes and 163 tooling tests. ./verify docker passed in 285,177 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Overlapping verification spanned 285,177 ms.

### Integration

- Independent full and Docker CI passed. After corrections to validation fields and late evidence handling, Standards, Spec and CodeRabbit reported zero findings.
- Fast-forwarded feature/experiment-definitions to d49c0469a90d9f73c2b6ecd1445cbd1ec5feb3a0. Ticket review passed on the source and destination before this tracker update. The retirement guard retained the unregistered checkout.

### Assembled feature correction

Two sessions exercised deletion and same-name replacement of a control during a control edit and during a child edit. Both saves returned 404. Both Chromium sizes retained the drafts for copying or dismissal and verified the replacement at its new address. See ticket 03 for verification.

### Assembled feature CodeRabbit correction

Chromium now verifies the required state of the typed name alongside the existing checks for incorrect input, cancellation and fresh confirmation. See ticket 03 for verification.

### Assembled feature CodeRabbit confirmation error

Chromium failed when a mismatched synthetic name reached the server and the confirmation field lacked the error association. The journey alters one outgoing deletion because the button already prevents typing a mismatch and submitting it. The server handles the rejection. Commit 67285fc0c3186d7cea22325717423651c525b1ce links the displayed name or impact alert to the typed field and exposes its invalid state. Cancelling and reopening clears both. Both Chromium sizes passed. See ticket 03 for verification.

### Assembled feature CodeRabbit recheck

After another session deleted and recreated Gate, typed confirmation against the original returned 404. Both Chromium sizes verified that the draft survived, stale control and child actions disappeared and the replacement remained active. See ticket 03 for verification.
