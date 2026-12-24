# 02: Manage experiment definitions

**What to build:** Add models, conditions and evaluation variants from a control and see when its configuration is ready.

Blocked by: 01

Status: claimed

User stories: 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 27, 29

- [ ] Allow distinct strategy settings, overlapping conditions and multiple evaluation standards. Give each entry a permanent identifier. Store metadata without automation logic.
- [ ] Apply the same validation, privacy guidance and name matching as controls. Enforce uniqueness within control and type even under concurrent creation. Allow reuse across types and controls.
- [ ] Update summaries and details with accurate counts and every missing active type. Ready requires at least one active entry of each type. Every active combination is available without registration. Do not imply that evidence is arriving.
- [ ] Verify scope, concurrent conflicts and validation boundaries via HTTP. Exercise each creation flow, draft recovery and the transition to Ready after reload on desktop and mobile.

## Comments

Claimed on t3/manage-experiment-definitions at feature/experiment-definitions base 07c3e7642958d046ec667c60b2046c3a56a77857. Approved boundaries are HTTP/Inertia/JSON including concurrent writes, desktop and mobile Chromium, trial and Docker with private synthetic fixtures.
