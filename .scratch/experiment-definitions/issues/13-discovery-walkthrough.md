# 13: Discovery acceptance walkthrough

**What to build:** Run a command against a live synthetic trial to see how discovery follows an operator rename.

Blocked by: 07, 12

Status: resolved

Base: feature/experiment-definitions 48519f03d1d38da235b24ccbfb90b3032e9c7085

Branch: t3/experiment-discovery-walkthrough

User stories: 16, 30, 31, 33, 35, 37, 38

- [x] Authenticate privately, list controls and discover a complete experiment. Guide the operator through a browser rename and show that the new name resolves to the original identifier.
- [x] Show readable results and actionable failures without exposing tokens, private headers or raw request logs. Use only the intended trial and keep the API read-only.
- [x] Verify the command against an isolated running trial before and after a rename, including failure handling and credential privacy. Document the steps and expected output.

## Comments

### Implementation and verification

- Confirmed 07 and 12 resolved. Claimed at the assigned feature tip and ran `./setup --parallel`. Checked the installed Laravel for Rust 0.4.0 configuration, routing and testing guides.
- Red then green through the public launcher. Missing trials first failed with an unrecognized action. The browser journey then failed for missing experiment output. Early Enter and rejected authentication each failed for missing recovery guidance before their fixes. All four tests passed with `TMPDIR=/var/tmp ./verify focused tooling test_discovery` (4.734 s).
- A disposable local populated trial lists controls and the Garden lights experiment over authenticated HTTP. Chromium at 375×812 renamed Timer to Clock. The command looked up Clock and matched the original identifier. Tests cover missing, empty and stopped trials, premature Enter, EOF, rejected credentials and private output. See docs/trial.md for steps, expected results and reset.
- Discovery runs before any launcher cleanup. Only local populated servers receive the per-run credential. The private session becomes available after readiness, and the command checks the serving process still holds the session lock after connecting. No API writes or production changes.
- Merging feature/experiment-definitions reported already up to date at 48519f03. Verified 6fecccc1332af8c7af57f40ca2547c95949dd08a. `TMPDIR=/var/tmp taskset -c 12-15 ./verify full` passed in 488,900 ms including 32 Rust tests, frontend checks, browser journeys and 166 tooling tests including interrupted reset and isolation. Concurrent `./verify docker` passed in 540,699 ms with 5 lifecycle, 7 deployment and 14 recovery tests. Combined verification span was 541,116 ms.
- Only this ticket changed after verification. Remains claimed for coordinator CI and independent reviews.

### Correction after independent findings

- Reproduced application-storage session files, missed lowercase Clock conflicts, false identifier failure after a lowercase browser rename and an unbounded wait after changed prompt output. Each regression failed before correction.
- Moved per-run credentials to owner-only Linux shared memory scoped by absolute trial path. Normal shutdown removes the session. A subsequent start, reset or retirement clears interrupted sessions under the trial lock. Synthetic tests check permissions, name and checkout isolation, and zero bytes sent to a replacement listener after forced shutdown.
- Scoped API lookups now check Timer and Clock before prompting. After the browser edit, discovery compares identifiers and prints the escaped returned spelling. Chromium covers both Clock and clock plus an existing clock. Prompt reads use a single monotonic deadline with process cleanup.
- All nine discovery tests passed with `TMPDIR=/var/tmp ./verify focused tooling test_discovery` (9.434 s). Merging feature/experiment-definitions reported already up to date at 48519f03. Verified 43f209724d922a04b584c84882f6a0bf60acabdd with `TMPDIR=/var/tmp taskset -c 12-15 ./verify full` (318,712 ms, 32 Rust tests, frontend and browser checks, 171 tooling tests) and concurrent `./verify docker` (400,837 ms, 5 lifecycle, 7 deployment and 14 recovery tests). Both passed in a combined 400,842 ms span.
- Only this ticket changed after verification. Remains claimed for coordinator follow-up.

### Listener ownership correction

- Red at the public launcher boundary. A disposable populated fixture kept the child alive without binding while an unrelated loopback listener answered readiness with HTTP 200. The session appeared despite the child owning no listener.
- Green with `TMPDIR=/var/tmp ./verify focused tooling test_discovery` (10 tests, 20.272 s). The fixture checks unauthenticated readiness, failure without a startup guide and no published session. Browser renames, isolation and interrupted shutdown with port reuse still pass.
- Before publication the launcher now matches the unique listening IPv4 socket for the trial address and port to an open descriptor of the live child via Linux procfs. Missing or ambiguous ownership fails closed. The post-connect session lock check remains in place.
- Merging feature/experiment-definitions reported already up to date at 48519f03. Verified 0c95a6954cca8dbc02e9b3e86f324e0d699eacd2 with `TMPDIR=/var/tmp taskset -c 12-15 ./verify full` (293,472 ms including 172 tooling tests) and concurrent `./verify docker` (5 lifecycle, 7 deployment and 14 recovery tests). Both passed in a combined 361,174 ms span. Only this ticket changed afterward. Remains claimed for coordinator follow-up.

### Draining trial correction

- Red with `TMPDIR=/var/tmp taskset -c 12-15 ./verify focused tooling test_discovery_draining`. A disposable synthetic child closed its listener and stayed alive with the inherited lock. After the rename prompt the replacement received a request byte.
- Green with `TMPDIR=/var/tmp taskset -c 12-15 ./verify focused tooling test_discovery` (11 tests, 12.921 s). The replacement accepted the connection and received zero bytes. The command exited with restart guidance.
- The private session records the child PID and inherited descriptor. After each connect, discovery checks the lock, matches the unique established server socket to the child via Linux procfs and verifies its inherited descriptor refers to the same session file. Missing or ambiguous ownership stops the request before transmission. Startup still checks listener ownership.
- Merging feature/experiment-definitions reported already up to date at 48519f03. Verified f39f5da98e723f368aaabab8efaf3d9e6220f2b7 with `TMPDIR=/var/tmp taskset -c 12-15 ./verify full` (357,988 ms including 173 tooling tests) and concurrent `TMPDIR=/var/tmp taskset -c 12-15 ./verify docker` (489,145 ms, 5 lifecycle, 7 deployment and 14 recovery tests). Both passed in a combined 489,147 ms span. Only this ticket changed afterward. Remains claimed for coordinator follow-up.

### Refresh after independent reviews

- Standards and Spec reviews were clean before the refresh. Merged feature/experiment-definitions at 36e9f812f69542bb10fb0e4d06d6077814204fbe into 48e6df53b5599ed2e1c8533c3f0cd9cf1e7f16ce. Kept both adjacent test blocks in the only conflict, retaining all discovery cases and the populated marker-write retry.
- Checked the automatic merges against both parents. Browser journeys still exercise definition and control deletion, existing lowercase name conflicts and renames to Clock or clock. Private discovery still verifies listener ownership before publishing the session and established connection ownership before sending credentials.
- Verified a8737f17461e75dceeededc19558e3f5a208bfa3 with `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` (298,590 ms, 47 Rust tests, frontend and browser checks, 174 tooling tests) and concurrent `TMPDIR=/var/tmp taskset -c 0-7 ./verify docker` (297,541 ms, 5 lifecycle, 7 deployment and 14 recovery tests). Both passed in a combined 298,594 ms span. Only this ticket changed afterward. Remains claimed for coordinator follow-up.

### Resolution

- Resolved the privacy, isolation, rename and timeout findings. Final Standards, Spec and CodeRabbit reviews reported no findings.
- Independent full and Docker CI passed. Verified CI and review receipts before fast-forwarding feature/experiment-definitions to 3ab1e69b131c93d66e72464605fdd1d6299695e3. Destination review passed at that commit.
- The integration guard retained the unregistered source checkout.
