# 05: Copy permanent identifiers

**What to build:** Copy a control or definition identifier without cluttering the management interface.

Blocked by: 02

Status: claimed

User stories: 17, 29

- [ ] Provide a discreet, accessible Copy ID action for controls and all three definition types. Copy only the selected identifier and communicate success or failure accurately.
- [ ] Check the copied value against the same entry after reload. Exercise keyboard and touch use on desktop and mobile, including a usable alternative if clipboard access is unavailable.

## Comments

Claimed on t3/experiment-copy-id at feature/experiment-definitions base 401752c6d27f73819b947c0139f02700e97025fd. Approved synthetic checks use desktop and mobile Chromium for clipboard behavior, HTTP/Inertia for persisted identity and trial and Docker for regression coverage.
