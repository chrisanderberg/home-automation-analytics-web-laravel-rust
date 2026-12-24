# 01: Create and browse controls

**What to build:** Open a shared collection at the home page and create a persistent control with its own management page.

Blocked by: None

Status: resolved

User stories: 1, 2, 3, 4, 5, 6, 11, 14, 15, 27, 28, 29

- [x] An empty installation offers Create your first control and a separate, clearly labelled synthetic comparison. The existing comparison and trial selection still work without seeding controls.
- [x] Create the control, All condition and Default evaluation variant atomically with permanent identifiers and no model. Show an Incomplete summary, counts, all three groups and the missing model on the detail page.
- [x] Require a nonblank name up to 100 characters after trimming and collapsing Unicode whitespace. Preserve capitalization, enforce installation-wide Unicode case-insensitive uniqueness even under concurrent writes, and limit optional descriptions to 2,000 characters.
- [x] Keep invalid drafts, explain safe metadata entry and document shared, unauthenticated browser access on a trusted home network. Keep submitted metadata and request contents out of diagnostics.
- [x] Use HTTP tests for boundaries, conflicting creates, persistence and visibility from a second session. Exercise empty setup, validation recovery, navigation, reload and the separate comparison in desktop and mobile Chromium.

## Comments

Claimed on t3/create-experiment-controls at original feature/experiment-definitions base 4262d3c9644c5706528048e77a2698b169986ded.
Approved seams include HTTP/Inertia for persisted state, validation and concurrent writes, desktop/mobile Chromium for navigation and retained drafts, and trial/Docker checks for operational compatibility.

### Implementation and focused verification

- Empty collection and comparison. The HTTP test first returned 404 on /comparison. Moving the existing example and rendering Controls/Index at / made both HTTP tests pass. The trial guide test failed until the launcher directed operators to the separate comparison. The trial banner still shows the selected example model.
- Persistence and defaults. POST /controls first returned 404. The passing HTTP test follows the new identifier from another session and checks summary counts, All and Default identifiers across reads, no models and a missing control response. Laravel generates UUIDs and creates all three records in one SQLite transaction. Model management and the transition to Ready belong to 02.
- Validation. Oversized input initially redirected successfully. HTTP checks now cover blank names, 100 and 101 Unicode characters, spacing, capitalization and descriptions of 2,000 and 2,001 characters. Concurrent equivalent names initially both redirected. ICU full case folding, a unique name key and a duplicate check inside the SQLite write transaction give one success and one field error. Two independent production-mode HTTP clients also verified one redirect and one 422 against disposable file-backed SQLite, with synthetic metadata excluded from diagnostics.
- Browser. Chromium initially failed at the first action. Both 1280×800 and 375×812 now exercise the comparison, empty collection, blank and conflicting drafts, defaults, summary navigation and reload. Each local viewport uses a fresh database. Supplied deployment origins run only the read-only comparison. The form explains safe metadata and README documents trusted-network access without browser authentication.
- Recovery. The old backup fixture failed because removing the jobs migration left a gap after adding controls. It now simulates the complete earlier schema. A second test demonstrated that a missing conditions table went undetected. Recovery now checks all three new tables when their migration is present.

### Verification and handoff

- ./setup --parallel passed. Applied the new migration to the local worktree after implementation.
- ./verify full passed after correcting one Clippy needless borrow. Six Rust tests, frontend checks and build, both Chromium viewports and 155 tooling tests passed.
- Both focused Docker recovery regressions passed. ./verify docker passed all 5 lifecycle, 6 deployment and 10 recovery tests, including the uncached build, comparison journey, replacement and restore.
- Merging feature/experiment-definitions into the candidate branch reported already up to date at the original base. Implementation commit 1bb8892e8c2a782e0c06d9653ddea4b460da89cb. Remaining changes are this tracker entry.
- Claimed pending independent CI, Standards, Spec and applicable CodeRabbit review. Coordinator owns reviews, metrics and integration. No push or deployment.

### Standards corrections

- The second-session HTTP regression initially failed because the conditions prop included control_id. The detail page now receives only id and name for each condition and evaluation variant. The test checks both complete arrays on reload.
- NewControl uses the Laravel 0.4.0 Control fill mapping. The handler normalizes the validated name before checking length, computes name_key on the server and spreads only declared input fields into create!. All four controls HTTP tests passed, including Unicode boundaries and concurrent duplicates.
- Verified f94c5898f7cbc0794fd71c860bbac734d42af479 with ./verify full (six Rust tests, frontend checks and build, desktop and mobile Chromium, 155 tooling tests) and ./verify docker (five lifecycle, six deployment and ten recovery tests). Both passed. The feature branch was already merged at 4262d3c9644c5706528048e77a2698b169986ded. Ticket remains claimed for independent verification and review.

### Integration

- Independent clean full and Docker CI passed. Standards reported two findings, both corrected with zero on recheck. Spec reported zero findings in both rounds. CodeRabbit reported zero findings.
- Fast-forwarded feature/experiment-definitions to 9ba9a0816e83b5032103f7635a5cabdf0eea120f. Review passed on the destination. Verified the stored CI receipt against the original target tip 4262d3c9644c5706528048e77a2698b169986ded because the live CI check keys receipts to the current tip.
- No outstanding ticket findings. The retirement guard retained the unregistered checkout.
