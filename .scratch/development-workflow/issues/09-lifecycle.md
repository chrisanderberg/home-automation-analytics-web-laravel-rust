# 09: Docker lifecycle and privacy verification

**What to build:** Verify an upgrade and recovery using disposable deployment resources.

Blocked by: 05, 07, 08

Status: resolved

- [x] Build cleanly, start, check migrations and health, then run a representative Chromium journey.
- [x] Replace the container and verify persisted state, backup and restoration. Include synthetic evidence submission when available.
- [x] Check logs and diagnostics for synthetic disclosure markers, verify production defaults and clean up on failure and success.

## Comments

- Claimed on workflow/09 at 7598bca. Agreed boundaries are ./verify docker, disposable Compose, Chromium, backup and restore, and production diagnostics.

Added ./verify docker. The first focused tests failed because the command
was missing, then because it omitted deployment and recovery checks. The
privacy test first failed without the disclosure check. All now pass,
including failure propagation and rejection without echoing a marker.

Passed ./setup --parallel and ./verify full with both Chromium viewports
and 39 tooling tests. ./verify docker passed two lifecycle and privacy
tests, five deployment probes and four recovery tests. Compose rebuilt
without cached layers and published an ephemeral loopback port. Verified
migrations, non-root operation, production settings, healthy startup,
Chromium and privacy before and after replacement and after fresh-volume
recovery. Container logs, health diagnostics and the HTTP error response
contained no synthetic markers or generated key. The API currently has
only a version route, so the persistence probe uses a synthetic SQLite row.

Injected an assertion failure after replacement in another disposable run.
Verified removal of the temporary directory and absence of containers,
volumes, networks and images labeled for that project. Normal teardown
also succeeded. The test port override requires Compose 2.24.4 or later.
Independent reviews, CodeRabbit and integration remain pending.

Standards review of 2cc7aa9 reported zero findings. Spec review identified
that Chromium ran before the migration assertion. A focused Docker run
checking the order reproduced this failure. Moved the assertion directly
after the health check on every launch. The focused run then confirmed
migration history before Chromium on initial startup, replacement and
restoration. ./verify full passed with both viewports and 39 tooling tests.
./verify docker passed two lifecycle and privacy tests, five deployment
probes and four recovery tests. Fresh reviews and integration remain pending.

Standards and Spec reviews of 7ae90f4 reported zero findings. CodeRabbit
blocked on two minor issues. Focused tests reproduced lost DOCKER_HOST,
missing remote context rejection and Chromium holding a stalled loopback
connection open after timeout. Docker checks now preserve DOCKER_HOST and
DOCKER_CONTEXT, require a local Unix socket and keep application settings
isolated. Verified the local daemon through a temporary socket alias and a
named context. The browser runs in a new process group with graceful
termination followed by forced cleanup on interruption. The stalled
connection closed on timeout. A separate observer counted 11 descendants
and zero live descendants after the test.

./verify full passed with 39 tooling tests and both Chromium viewports.
The first clean Compose build returned exit 1 without a specific cause.
An isolated diagnostic rebuild and ./verify docker both passed on retry
with three lifecycle and privacy tests, five deployment probes and six
connection and recovery tests. Fresh reviews and integration remain pending.

Standards and Spec reviews of a083e25 reported zero findings. CodeRabbit
flagged a race between Chromium startup and the three-second timeout.
Delaying npm startup by four seconds reproduced the failure at accept().
The regression now allows up to 30 seconds for the first request, then
times out the stalled journey after one second and checks for EOF after
process cleanup. The delayed test passed twice. Normal journeys retain
their 60-second timeout.

./verify full passed with 39 tooling tests and both Chromium viewports.
./verify docker passed three lifecycle and privacy tests, five deployment
probes and six connection and recovery tests. Fresh reviews and
integration remain pending.

Integrated 30567d799b77c972dc035f58a3cb30781d5c11a4 into
feature/development-workflow by fast-forward from 7598bca. Independent
Standards and Spec reviews each reported zero findings. CodeRabbit passed
at the info threshold with zero findings. ./verify full passed both
Chromium viewports and 39 tooling tests. ./verify docker passed three
lifecycle and privacy tests, five deployment probes and six connection
and recovery tests. Verified clean builds, migrations, health, Chromium,
production defaults, privacy, persistence across replacement, backup and
fresh-volume recovery using synthetic SQLite data. Verified cleanup on
success and failure.
