# 06: Resettable synthetic operator trials

**What to build:** Give the operator a persistent, identifiable trial independent of tests and development.

Blocked by: 02, 04

Status: resolved

- [x] Start with deterministic examples and a visible synthetic indicator. Print a URL, walkthrough, expected outcomes and reset instructions.
- [x] Preserve state across restarts and unrelated tests. Reset only the selected trial and confirm the original state returns.
- [x] Default to loopback. Require explicit opt-in for protected LAN access. Retire the trial without disturbing other instances.

## Comments
Claimed by workflow/06 at 62708ab.

Implemented `./trial start|reset|retire NAME` and docs/trial.md.
Each trial keeps its own key, SQLite database and lighting model choice
in storage/app/trials/NAME. A shared Inertia prop drives the synthetic
banner. The CLI switches the example between Sunset and Fixed time.
Interactive comparison remains ticket 15. The launcher always binds
to loopback. Optional LAN use requires an operator-managed authenticated
HTTPS reverse proxy and an explicit origin on each launch.

Focused real command and HTTP tests failed first on the missing launcher,
then unsupported model selection, then unsupported protected origin.
The proxy readiness check also failed until it supplied the configured
Host header. All three tests passed, covering the guide and visible
banner, simultaneous trials, persistence across restart and disposable
SQLite migrations, reset, retirement, busy locks, an unchanged synthetic
development database and secure cookies for the proxy origin. No LAN
listener or external proxy was deployed. Authentication is the operator's
proxy responsibility.

At feature base 62708ab, ./setup --parallel and ./verify full passed,
including Rust formatting, strict locked Clippy, locked tests, frontend
types, style, production build and 27 tooling tests. Chromium awaits
ticket 05. Independent local CI and project review enforcement remain
bootstrap work. Independent reviews and integration pending coordinator.

Standards review of dd566f0 found no issues. Spec review found that
restarting a trial discarded a free port. The new CLI test failed on
the changed URL. The launcher now saves each trial's port after HTTP
readiness and requests it on restart. The focused test passed for reuse,
a live listener forcing fallback and reuse of the replacement URL.
At feature tip 62708ab, ./verify full passed including 28 tooling tests.
Fresh reviews of the corrected candidate remain pending.

Merged feature tip f9b6ae7. Repeated ./setup --parallel and ./verify full
successfully with Chromium welcome journeys at 1280×800 and 375×812 and
33 passing tooling tests.

Spec review of 6880540 was clear. Standards review reported one low
finding for repeated server shutdown logic. Setup now provides a shared
stop_server helper. Browser checks and setup retain a three-second
timeout and trials retain five seconds. Setup remains standalone.
./verify full passed including Chromium and 33 tooling tests.
Fresh reviews pending.

Standards and Spec reviews cleared 1c94ab8. CodeRabbit reported one
minor finding. The printed restart commands dropped the protected
origin. The focused proxy test failed on the missing option and passed
after both commands began sharing a shell-quoted restart command.
A separate local launch still omits the option. ./verify full passed
including Chromium and 33 tooling tests. Fresh reviews pending.

Standards cleared 8b8e705. Spec review found one low issue with reset
discarding the port. The focused CLI test failed on URL comparison
after reset. Reset now retains the validated preferred port and retirement
still deletes it. The test passed with Sunset at the previous URL.
./verify full passed including Chromium and 33 tooling tests.
Fresh reviews pending.

Both local reviews cleared 43810d9. CodeRabbit found one minor issue
with unhelpful startup errors. The CLI regression test failed for all
three simulated child failures, then passed for key generation, migration
and serving. Diagnostics give a relative trial directory, stage, status
or timeout and troubleshooting hint. Child output is discarded and
exception details stay private. Key generation and migration each have
a 30-second timeout. ./verify full passed including Chromium and 34
tooling tests. Fresh reviews pending. CodeRabbit quota exhausted.

Both independent reviews cleared 423a6c6. CodeRabbit returned an
incomplete gate with one unverified concern. Laravel Rust 0.4.0
KeyGenerate writes .env with std::fs::write without rollback. A real
CLI test starting with an empty trial .env failed after a 15-second
HTTP readiness timeout. Trials now share setup's missing or blank key
check. The same test passed for HTTP startup and an unchanged key on
restart. Nonempty keys are never forcibly replaced. ./verify full
passed including Chromium and 35 tooling tests. Fresh reviews pending.

Merged feature tip f16bd11 into workflow/06. The template retained the
conditional synthetic banner and the removal of external fonts.
./verify full passed including Chromium and 36 tooling tests. All five
native deployment probes passed with python3 -B tests/deployment.py.
Fresh independent reviews and CodeRabbit remain pending.

Integrated 744306de3a43c2fc0b15719519005323bd414185 into
feature/development-workflow by fast-forward from f16bd11. Verified all
three criteria through the synthetic banner and walkthrough, persistence
and reset in isolated trials, loopback binding, protected origin opt-in
and retirement. External proxy authentication remains operator-managed.
./verify full passed including Chromium and 36 tooling tests. All five
native deployment probes passed. Independent Standards and Spec reviews
each returned zero findings. CodeRabbit completed with zero findings
and passed at the info threshold.
