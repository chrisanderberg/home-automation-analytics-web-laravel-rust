# 07: Production Docker and Compose deployment

**What to build:** Install a single application container from a clean checkout with persistent local storage.

Blocked by: 01

Status: claimed

- [ ] Document secret generation and launch through Compose. Package the native server and built assets without runtime Node or external services.
- [ ] Run as an unprivileged user, publish on loopback by default and document protected remote access and one instance per volume.
- [ ] Migrate before serving, fail closed on startup errors and verify safe production logging, telemetry and debugging defaults.

## Comments
Claimed by workflow/07 at 3e58908. Test Compose configuration and native startup, including migration failure and synthetic HTTP privacy probes.
