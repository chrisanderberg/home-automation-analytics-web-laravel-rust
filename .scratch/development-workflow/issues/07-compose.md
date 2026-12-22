# 07: Production Docker and Compose deployment

**What to build:** Install a single application container from a clean checkout with persistent local storage.

Blocked by: 01

Status: resolved

- [x] Document secret generation and launch through Compose. Package the native server and built assets without runtime Node or external services.
- [x] Run as an unprivileged user, publish on loopback by default and document protected remote access and one instance per volume.
- [x] Migrate before serving, fail closed on startup errors and verify safe production logging, telemetry and debugging defaults.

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

Docker access restored. Merged feature tip 439ba33 at 4465951 and reran
./verify full (all available checks passed, including 18 tooling tests)
and python3 tests/deployment.py (four passed).

Built a clean git archive with Docker Engine 29.1.3 and Compose 2.40.3
in a disposable project. The generated runtime key enabled healthy startup
on 127.0.0.1:8000. The native app, data directory and SQLite file used
UID/GID 10001. Node and the production environment file were absent.
Confirmed production, debug, logging and telemetry settings. The home
page and compiled JavaScript returned 200. Synthetic query, user agent
and missing route markers stayed out of container logs. Forced replacement
preserved the volume marker and byte-identical SQLite file with four
migrations and two synthetic sessions. A malformed key and a damaged
SQLite file each caused exit 1 without leaking their markers.

Removed the disposable containers, image, volume, network and scratch
files. Coordinator reviews and integration remain pending. Chromium,
backup and restore, automated lifecycle coverage and independent local CI
await their bootstrap tickets.

Independent Standards and Spec reviews returned zero findings on 90298ab.
CodeRabbit identified one minor issue with Compose plugin discovery.
A failing probe demonstrated that Docker lost HOME and DOCKER_CONFIG.
The probe now preserves both when set, keeps the synthetic key and excludes
unrelated Compose overrides. Confirmed actual Docker CLI discovery using
disposable plugin wrappers in both supported locations. All five deployment
tests and ./verify full passed, including 18 tooling tests. The feature tip
remained 439ba33 and only probe code changed, so the prior clean Docker
build and lifecycle results still apply. Fresh reviews pending.

Merged feature tip 62708ab at d2f1ebf. ./setup --parallel, ./verify full
(including 24 tooling tests) and all five deployment probes passed. Built
a clean git archive in a fresh Compose project. Docker rebuilt the assets
with the updated Vite configuration and reused unchanged Rust layers.
All five referenced JS and CSS assets returned 200. Rechecked health,
loopback binding, UID and GID ownership, production settings and privacy
markers. Forced container replacement retained the volume marker and
byte-identical migrated SQLite database. Invalid key and damaged database
startup each exited 1. Removed the disposable project, volume, image and
scratch files. Fresh reviews pending.

Standards and Spec passed on a1a8256. CodeRabbit was incomplete with two
findings. Reproduced startup failure without the default binary and Vite
HTTP 403 beneath storage/target ancestors. Deployment now uses the same
Cargo artifact discovery as setup tests. Five probes passed with an
explicit host CARGO_BUILD_TARGET and no default executable. Vite now
anchors both private directory patterns to the escaped project path.
Simultaneous checkouts under storage and target served live edits. Storage,
target and environment probes were denied even under a bracketed path.
Separately, live edits timed out with literal brackets in the ancestor,
including with custom watch exclusions removed. This Vite limitation
remains open outside the two findings.

On 9c5c6e1, ./verify full (24 tooling tests) and all five native deployment
probes passed. Built a clean archive with Compose. Verified loopback,
health, non-root ownership, production settings, five assets and absence
of the synthetic request marker from logs. A live SQLite checksum differed
across replacement in the first run. Repeated with stopped snapshots and
verified integrity and retention of all four migrations, the synthetic
session and a volume marker. Invalid key and damaged database each
exited 1 without exposing their marker. Removed disposable resources.
Fresh reviews remain pending. Browser, backup and restore, automated
lifecycle and independent CI checks await bootstrap tickets.

Merged feature tip f9b6ae7 including ticket 05 at 73256a8. Setup with
--parallel, ./verify full (29 tooling tests) and all five native deployment
probes passed. The Chromium welcome journey passed at 1280×800 and 375×812
against both native and disposable Docker installations.

Built a clean archive with the updated npm lockfile. Confirmed loopback,
health, UID/GID 10001, production defaults, five compiled assets and
absence of synthetic request markers in logs. Forced replacement retained
the volume marker, four migrations and three synthetic sessions. Both
stopped snapshots passed SQLite integrity checks. Invalid key and damaged
database each exited 1 without exposing their marker. Removed the project,
volume, image and scratch files. Fresh reviews pending. Recovery,
automated Docker lifecycle and independent CI await bootstrap tickets.

Spec review returned zero findings on 83c1dd7. Standards identified one
low-severity issue. A synthetic public/hot file made the native deployment
homepage omit /build/ URLs. The fixture now copies only public/build into
its disposable public directory. All five probes passed both with the
synthetic hot file present and after its removal. The probe left its
contents unchanged. ./verify full passed including both Chromium viewports
and 29 tooling tests. Only the native probe changed, so the prior Docker
results still apply. Fresh reviews pending.

Independent Standards and Spec reviews returned zero findings on 1aad56d.
CodeRabbit reported one minor shutdown issue. Suspending a synthetic
./dev supervisor reproduced TimeoutExpired. The test fixture now gives
the supervisor a separate session and always closes stdout. On timeout
it suspends the supervisor, uses ps to identify its direct child group
leaders, kills those separate groups and the supervisor group, and waits
for the supervisor. The focused regression verified both ports closed,
the worker exited, repeated stop was safe and another checkout continued
serving. ./verify full passed both Chromium viewports and 30 tooling tests.
All five deployment probes passed. Only test tooling changed, so the
prior Docker evidence still applies. Fresh reviews pending.

Independent Standards and Spec reviews returned zero findings on 587c5d2.
CodeRabbit reported one minor browser origin validation issue. The focused
CLI test reproduced acceptance of a backslash path on a synthetic HTTPS
host. Verify now rejects backslashes before parsing. The regression covers
HTTP and HTTPS, ordinary paths, fragments and invalid ports and checks
that no command runs or private marker appears. The focused test passed,
./verify full passed both Chromium viewports and 30 tooling tests, and
all five native deployment probes passed. Only verification tooling
changed, so the prior Docker evidence still applies. Fresh reviews pending.

Integrated be7aa51a90bcb585c558ccda47b2f8952a3194ab into
feature/development-workflow by fast-forward from f9b6ae7. Verified all
three criteria through the documented Compose launch, native runtime and
built assets, non-root loopback service, protected access and single-instance
guidance, migrations, startup failures and production privacy checks.
The disposable Docker results above apply to the unchanged production
files. ./verify full passed both Chromium viewports and 30 tooling tests.
All five native deployment probes passed. Independent Standards and Spec
reviews each returned zero findings. CodeRabbit completed with zero
findings and passed at the info threshold. Automated Docker lifecycle
coverage, recovery and independent CI await later bootstrap tickets.
