# 07: Production Docker and Compose deployment

**What to build:** Install a single application container from a clean checkout with persistent local storage.

Blocked by: 01

Status: claimed

- [ ] Document secret generation and launch through Compose. Package the native server and built assets without runtime Node or external services.
- [ ] Run as an unprivileged user, publish on loopback by default and document protected remote access and one instance per volume.
- [ ] Migrate before serving, fail closed on startup errors and verify safe production logging, telemetry and debugging defaults.

## Comments
Claimed by workflow/07 at 3e58908. Test Compose configuration and native startup, including migration failure and synthetic HTTP privacy probes.

Implemented a local multi-stage build and Compose service with one named
SQLite volume, UID/GID 10001, loopback publishing and a health check.
Documented production key generation, retention and authenticated tunneling.
Removed automatic external font requests. Disabled debug pages, tracing
exports and request logging. The entrypoint validates the generated key
format and runs migrations before replacing itself with the native server.

Red tests exposed absent Compose configuration and startup, external font
requests, missing health checks and startup with a malformed key. Green
on ./setup --parallel, python3 tests/deployment.py (four probes against
resolved Compose configuration and native build), bash -n docker-entrypoint,
docker compose config -q with synthetic settings and ./verify full after
formatting compose.yaml (Rust, frontend, production build, 15 tooling tests).
The probes verified successful migrations, HTTP health and absence of a
synthetic marker in output. Damaged SQLite and invalid keys stopped startup.

Docker build blocked by permission denied on /var/run/docker.sock. Image,
volume ownership, runtime behavior and replacement remain unverified.
Keep acceptance open pending Docker access and coordinator reviews.
Chromium, lifecycle coverage and independent CI await bootstrap tickets.
