# 06: Filter and refresh evidence

**What to build:** Let operators narrow the Evidence page and refresh it on demand without losing their place.

Blocked by: 02 Inspect accumulated evidence

Status: resolved

Branch: t3/implement-evidence-ingestion-ticket-06

Base: 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be

User stories: 19, 21, 22, 24

- [x] Combine independent model, condition and evaluation variant filters, include clearly marked archived choices and provide a clear action.
- [x] Distinguish no accumulated evidence from no filter matches. Preserve selections across refresh even when the last matching row disappears.
- [x] Show the last successful refresh time, update manually without polling and retain the previous successful timestamp on failure.
- [x] Exercise filtering, clearing and refresh in desktop and mobile Chromium using synthetic evidence, including an independent change between refreshes.

## Implementation verification

- `./setup --parallel` passed. Before implementation the HTTP test failed on missing filter choices and Chromium failed at the new filter and refresh step.
- Focused HTTP and desktop/mobile Chromium passed. Synthetic independent insertion and removal exercised combined selections, clearing and refresh. An aborted refresh preserved the last successful timestamp.
- `./verify full` passed in 292,531 ms on 7c63ff1 with the feature base current. Formatting, Clippy, 52 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests passed.

## Review corrections

- Spec review found that a deleted selection displayed “Any” while still filtering rows. Both Chromium sizes failed the new two-operator journey before the fix. Refresh now labels a missing selection as deleted and keeps its ID until cleared, even when another operator reuses the name. The journey verifies the replacement has a different ID and clearing restores unrelated evidence.
- Standards review found a table row count in the combined filter check. The journey now checks that 42 ms is visible and 9223372036854775807 ms is hidden, then visible again after clearing.
- Focused desktop and mobile Chromium passed. `./verify full` passed in 271,299 ms on 0e941af, including both Chromium sizes and 174 tooling tests. The feature branch remained at 13e704f.
- Spec re-review found two ambiguous model choices. Desktop and mobile Chromium failed the new check before the fix. All three filters now prefix definitions with “Active:” or “Archived:”, distinguishing “Active: Any” from “Any” and “Active: Sunset (Archived)” from “Archived: Sunset”. Deleted selections retain their label and identifier.
- Focused Chromium passed at both sizes. The feature base was current at 13e704f before `./verify full`, which passed in 251,499 ms on 2434084, including 52 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests.
- Spec re-review found that browser Back gave cached rows a new refresh time. Desktop and mobile Chromium failed the new history check before the fix. The server now sends a millisecond timestamp with the evidence rows. After “Back to control” and browser Back, Chromium verifies the restored row and its original timestamp.
- Both focused Chromium sizes passed, including failed refresh, deleted choice, label and visibility checks. The feature base was current at 13e704f before `./verify full`, which passed in 231,169 ms on 0d7267a, including both Chromium sizes and 174 tooling tests.
- Spec re-review found that concurrent edits could leave the bound control, evidence rows and filter choices out of sync. The handler now reloads the control and reads rows and all three choice lists in one SQLite transaction. The shared SQLite HTTP test holds the writer lock through route binding, then commits control and model archives together. It failed on the stale control before the fix and passed afterward.
- The feature base was current at 13e704f before `./verify full` on 87d6e14. Verification passed in approximately 235 seconds, including 53 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests.
- CodeRabbit flagged shared filter types in the component. Moved Choice, Choices and Combination to `resources/js/types/evidence.ts` and updated both consumers with type-only imports. Existing behavior and tests are unchanged.
- The feature base remained current at 13e704f. Full verification passed in approximately 220 seconds with 53 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests.
- Clean CI passed full verification and Docker for `8233af1ca9f5e5c2eeb6519cb08b4fd2947ef087`. Standards and Spec each reported zero findings. CodeRabbit passed. The review receipt passed before and after fast-forward to `feature/evidence-ingestion`.
