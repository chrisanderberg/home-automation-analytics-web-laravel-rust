# 09: Docker lifecycle and privacy verification

**What to build:** Verify an upgrade and recovery using disposable deployment resources.

Blocked by: 05, 07, 08

Status: claimed

- [ ] Build cleanly, start, check migrations and health, then run a representative Chromium journey.
- [ ] Replace the container and verify persisted state, backup and restoration. Include synthetic evidence submission when available.
- [ ] Check logs and diagnostics for synthetic disclosure markers, verify production defaults and clean up on failure and success.

## Comments

- Claimed on workflow/09 at 7598bca. Agreed boundaries are ./verify docker, disposable Compose, Chromium, backup and restore, and production diagnostics.
