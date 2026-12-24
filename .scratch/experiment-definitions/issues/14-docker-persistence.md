# 14: Docker persistence and privacy verification

**What to build:** Verify that replacing a container and rotating the discovery token preserve the shared experiment collection.

Blocked by: 06, 09

Status: resolved

Branch: t3/docker-trial-persistence

Base: feature/experiment-definitions at b3c3fddb63e58e1d021f91b2c0f746358b4bb875

User stories: 23, 28, 35

- [x] Use a disposable retained volume and synthetic entries to verify names, identifiers, independent archive states and evidence protection before and after replacement. Keep private fixture setup out of production interfaces.
- [x] Rotate the installation token on restart. Verify the old credential fails, the new credential discovers the same controls and browser management remains independent.
- [x] Retain startup and migration failure checks. Verify sensitive metadata, payloads and credentials stay out of logs and diagnostic output. Exercise the existing Docker verification path and clean up disposable resources without deploying.

## Implementation and verification

- Extended the Docker lifecycle suite on a disposable Compose project. Independent browser HTTP requests create a control and model, archive both and reactivate the control after replacement without a bearer token. Discovery confirms the same identity and reflects reactivation.
- Before and after replacement, the management page shows the original names and IDs, archived control and model, active All and Default definitions and evidence protection on all four entries. Only the private volume helper inserts a synthetic total. Exact counter recovery belongs to ticket 07.
- Red then green. Without rotation the old token returned 200 instead of 401. Changing the installation environment at replacement rejected the old token and preserved the listing under the new one. Without the private fixture the control lacked protection. With the fixture the focused replacement test passed.
- The diagnostic regression initially accepted private markers. It passed after extending the checks for both tokens, metadata and malformed input. The test checks container output, health diagnostics and HTTP errors without printing responses or credentials.
- Parallel setup passed. Merging feature/experiment-definitions reported already up to date at the claimed base. Concurrent verification on 6a13a1bf5cbe61d989530f49182db8ebc43b1bc6 passed. `./verify full` took 533678 ms including 27 Rust tests, frontend and Chromium checks and 155 tooling tests. `./verify docker` took 616658 ms including 7 lifecycle, 7 deployment and 13 recovery tests with startup and migration failure checks and disposable cleanup.
- Claimed pending coordinator CI, independent reviews and integration. No production changes or deployment.

## Traceback privacy correction

- Standards and Spec both found that unittest could print private fixture literals from failing source lines. The focused regression captured complete formatted failures in memory. Before the fix, 12 cases exposed markers across diagnostic checks, control assertions and the three POST requests.
- Moved fixture values away from failing lines and passed request data through variables. The focused regression passed all 13 cases, including a model identity mismatch. It checks for both tokens, the application key, metadata and payload markers while requiring a useful disclosure message, identity or description failure, or HTTP status mismatch. It replaces two narrower tests.
- The feature tip was already included at b3c3fddb63e58e1d021f91b2c0f746358b4bb875. Concurrent verification on 0a5b360e06c418d5e0724a6da8ff912b7662ae77 passed in 457770 ms overall. `./verify full` took 260885 ms with 27 Rust tests, frontend and browser checks and 155 tooling tests. `./verify docker` took 457768 ms with 6 lifecycle, 7 deployment and 13 recovery tests.
- Test-only correction pending independent rechecks and coordinator integration.

## Refresh after independent reviews

- Standards and Spec rechecks were clean after the traceback correction. Merged feature/experiment-definitions at 645a7f3d7a5c16896afcdd90b4f4fd0164651304 into 8212df5d82d77fd5c2a7a9b2432bef0ef0b692a5 without conflicts. The lifecycle suite is byte-for-byte unchanged, including the formatted failure report checks.
- Verified 74baf5fbd936d846338d3d1ff7f2aa8583d16782 with `TMPDIR=/var/tmp taskset -c 0-7 ./verify full` (296,181 ms, 47 Rust tests, frontend and Chromium checks, 174 tooling tests) and concurrent `TMPDIR=/var/tmp taskset -c 0-7 ./verify docker` (307,346 ms, 6 lifecycle, 7 deployment and 14 recovery tests). Both passed in a combined 307,346 ms span.
- Only this ticket changed after verification. Remains claimed for coordinator follow-up.

## Discovery assertion privacy correction

- Red. Injected a bare synthetic 64-hex marker into the trial guide in memory. The complete unittest reports for rejected credentials and both browser rename cases exposed a marker fragment in the regex match representation.
- Green. Both assertions now check a boolean and use a static message. Repeating the injection produced one expected failure per case with the disclosure message and no two consecutive marker characters anywhere in the rendered reports, including tracebacks. The patterns and inspected output are unchanged.
- Confirmed feature/experiment-definitions at 645a7f3d7a5c16896afcdd90b4f4fd0164651304 was already incorporated. With TMPDIR=/var/tmp and taskset -c 0-7, concurrent `./verify full` (232,469 ms, 47 Rust and 174 tooling tests) and `./verify docker` (293,855 ms, 6 lifecycle, 7 deployment and 14 recovery tests) passed in 293,856 ms overall.

## Integration

- Independent full and Docker CI passed on 37319cb896b51d80c49649cdb724dedc56724854. Standards, Spec and CodeRabbit reported zero remaining findings after the traceback and regex disclosure fixes.
- Fast-forwarded feature/experiment-definitions from 645a7f3d7a5c16896afcdd90b4f4fd0164651304 to 37319cb896b51d80c49649cdb724dedc56724854. Review passed on both checkouts. The integration guard retained the unregistered source checkout.

### Assembled feature correction

The complete formatted unittest report exposed a private synthetic marker in traceback source even though the assertion message was sanitized. Moved marker values out of request, concurrency and diagnostic calls. Related assertions now report static reasons without printing page contents, headers, configuration output or returned metadata.

The regression checks each diagnostic marker and induced request failures during discovery setup, the home page probe and competing control and definition writes. Each rendered report must contain the expected failure reason and exclude markers and extra diagnostic text. All seven deployment tests passed.

On 064536aca235af85e3e837070cea4142e71b7a79 with TMPDIR=/var/tmp and taskset -c 0-7, concurrent verification passed. `./verify full` took 236,066 ms with 47 Rust tests, frontend checks, production assets, both Chromium sizes and 174 tooling tests. `./verify docker` took 296,561 ms with 6 lifecycle, 7 deployment and 14 recovery tests. Only tracker comments changed afterward.

### Assembled feature CodeRabbit correction

The recovery test now edits each archived entry at revision 2. All 14 recovery tests passed, including the snapshot check for preserved identifiers, corrected metadata, archive status and unchanged combination totals. See ticket 03 for full verification.
