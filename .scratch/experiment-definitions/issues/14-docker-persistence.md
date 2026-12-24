# 14: Docker persistence and privacy verification

**What to build:** Verify that replacing a container and rotating the discovery token preserve the shared experiment collection.

Blocked by: 06, 09

Status: claimed

Branch: t3/docker-trial-persistence

Base: feature/experiment-definitions at b3c3fddb63e58e1d021f91b2c0f746358b4bb875

User stories: 23, 28, 35

- [ ] Use a disposable retained volume and synthetic entries to verify names, identifiers, independent archive states and evidence protection before and after replacement. Keep private fixture setup out of production interfaces.
- [ ] Rotate the installation token on restart. Verify the old credential fails, the new credential discovers the same controls and browser management remains independent.
- [ ] Retain startup and migration failure checks. Verify sensitive metadata, payloads and credentials stay out of logs and diagnostic output. Exercise the existing Docker verification path and clean up disposable resources without deploying.
