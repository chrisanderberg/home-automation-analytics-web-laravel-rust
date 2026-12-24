# 08: Verified OpenAPI documentation

**What to build:** Give integrators an OpenAPI contract that CI verifies against the running discovery behavior.

Blocked by: 07

Status: resolved

User stories: 30, 31, 32, 33, 34, 35, 36

- [x] Document every v1 discovery operation, bearer authentication, request constraints, response fields and errors. Include synthetic examples, versioning policy and intentional differences from Go.
- [x] Exercise actual HTTP operations for valid and invalid requests, missing configuration, credential errors, absent results, empty collections and independent archive states. Compare requests, statuses and response shapes with the documented contract.
- [x] Demonstrate that a deliberate contract mismatch fails verification, then restore agreement. Run the check through existing local and hosted CI paths without depending on Go or real credentials.

## Comments

Claimed on t3/experiment-openapi-tests at feature/experiment-definitions base 48519f03d1d38da235b24ccbfb90b3032e9c7085. Approved HTTP JSON tests compare synthetic discovery exchanges with OpenAPI. They exclude deployment and browser behavior.

### Implementation and verification

- Verified the assigned base and completed `./setup --parallel`. The collection test failed against an empty document, then passed for empty and populated HTTP responses. Each lookup test failed on its missing request contract before passing with its scoped schemas. The 401 and 503 tests failed on missing error contracts before passing on all four operations.
- The Unicode boundary test exposed a difference between regular expression whitespace and Unicode White_Space. Using the Unicode property in the name pattern fixed agreement for U+0085 and U+FEFF. The suite checks normalized length, types, exact fields, UUIDs, kinds, malformed bodies, media type, absent results, empty collections, independent archive flags, bearer challenges and synthetic examples.
- Deliberately changed Entry.archived from boolean to string. `./verify focused rust openapi` failed on list, control lookup and experiment lookup HTTP 200 responses and on examples. Restoring boolean returned all eight checks to green.
- The test-only JSON Schema validator has default features disabled. Local and hosted full verification already run the Rust tests with the lockfile. Only local checks ran here. No Go installation or operator credential is needed.
- Merging feature/experiment-definitions reported already up to date at 48519f03d1d38da235b24ccbfb90b3032e9c7085. Verified ab94a7284c3df636c1656c679170068d481d7ac9 in parallel. `TMPDIR=/var/tmp taskset -c 8-11 ./verify full` passed in 428429 ms including 40 Rust tests, frontend checks and build, browser journeys and 162 tooling tests. `./verify docker` passed in 662508 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Combined verification spanned 662561 ms. Ticket remains claimed pending coordinator checks and reviews.

### CodeRabbit follow-up

- Added raw JSON with repeated name on all three lookups and repeated kind or control_id on definition lookup. Otherwise valid Porch and All fixtures exercise HTTP 400 and the exact documented invalid_lookup response. Malformed JSON coverage remains intact.
- A deliberate 200 expectation failed on the control lookup with actual 400. Restoring 400 passed all eight focused OpenAPI tests. The feature merge was already up to date at 48519f0. On 4083627 both checks passed with TMPDIR=/var/tmp and CPUs 8–11. Full took 308851 ms and Docker took 428772 ms in parallel, spanning 428776 ms. Remains claimed for coordinator follow-up.

### Integration

- Independent clean full and Docker CI passed locally. The duplicate-field tests resolved the CodeRabbit finding. Final Standards, Spec and CodeRabbit reviews reported zero findings.
- The integration guard verified CI and review evidence, fast-forwarded feature/experiment-definitions to 1841dbd2aef97194ec67fa62dead8b1a09bd1f3c and verified review again on the destination. It retained the unregistered source worktree.
