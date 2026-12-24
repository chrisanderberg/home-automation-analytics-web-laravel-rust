# 05: Copy permanent identifiers

**What to build:** Copy a control or definition identifier without cluttering the management interface.

Blocked by: 02

Status: resolved

User stories: 17, 29

- [x] Provide a discreet, accessible Copy ID action for controls and all three definition types. Copy only the selected identifier and communicate success or failure accurately.
- [x] Check the copied value against the same entry after reload. Exercise keyboard and touch use on desktop and mobile, including a usable alternative if clipboard access is unavailable.

## Comments

Claimed on t3/experiment-copy-id at feature/experiment-definitions base 401752c6d27f73819b947c0139f02700e97025fd. Approved synthetic checks use desktop and mobile Chromium for clipboard behavior, HTTP/Inertia for persisted identity and trial and Docker for regression coverage.

### Implementation and verification

- Confirmed 02 resolved and ./setup --parallel passed. The dedicated management page uses one Copy ID component for the control and every definition. The accessible name includes the type and display name.
- Chromium initially failed to find Copy ID for the control. After implementation, a separate versionless Inertia request returned 409. The test now compares actual clipboard text with the matching saved entries in the reloaded page's Inertia response. Desktop Enter and mobile tap passed for the control, model, condition and evaluation variant.
- Rejected writes initially failed to show recovery. Both rejected writes and an absent API now announce failure and expose a read-only ID. Desktop Space and mobile tap passed, including full selection on focus or tap and no horizontal overflow.
- Merging feature/experiment-definitions reported already up to date at the claimed base. Verified 9caa4523b001f07ea2ad61b3f39e18733a07eb51. ./verify full passed in 393,508 ms including 17 Rust tests, frontend checks, both Chromium sizes and 155 tooling tests including trials. ./verify docker passed in 466,224 ms including lifecycle, deployment and recovery. Combined verification took 859,732 ms.
- Only this ticket changed after verification. Status remains claimed pending coordinator CI and reviews.

### Standards correction

- [x] Each Chromium case declares hasTouch. Browser setup, Copy ID activation and fallback selection use that same flag so resizing preserves desktop keyboard and mobile tap coverage. Assertions and product code are unchanged.
- The feature merge was already up to date at 401752c6d27f73819b947c0139f02700e97025fd. On 3803eced0cd9dffeed88ff8644b029c5a132714d, ./verify full passed in 188,348 ms including both Chromium journeys and 155 tooling tests. ./verify docker passed in 499,364 ms including 5 lifecycle, 7 deployment and 11 recovery tests. Combined verification took 687,712 ms.
- Only this claimed ticket changed after verification.

### Integration

- Independent clean full and Docker CI passed. Standards found one warning and cleared the correction. Spec found no issues in either round. CodeRabbit reported no findings.
- Integrated c3cadff997de739feebda1030b342a8c78631992 into feature/experiment-definitions. Review checks passed in both checkouts before this tracker update. No outstanding findings. The retirement guard retained the unregistered source checkout.
