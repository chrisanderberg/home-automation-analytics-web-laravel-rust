# 10: Project review skill and CodeRabbit enforcement

**What to build:** Make review reproducible and reject pushes with stale or missing approval evidence.

Blocked by: 01

Status: resolved

- [x] Compose a local skill with the upstream review skill. Run separate fresh Standards and Spec reviewers concurrently before CodeRabbit.
- [x] Pin the original base and context. Run fresh committed reviews with the assertive project policy and record local receipts.
- [x] Test clean, disputed, incomplete, warning, quota, malformed, stale and tampered results. Require zero findings and never buy credits automatically.
- [x] Exercise the real CLI on a suitable synthetic change. Install a pre-push guard safely and reject unreviewed revisions without overwriting existing hooks.

## Comments

Claimed on workflow/10 from 3e58908. Test the review command and Git pre-push hook in disposable histories with simulated CLI output.

Implemented project-review, the assertive policy and ./review. The
coordinator attests to both independent passes and synthetic content.
Private receipts in the Git common directory survive fast-forward and
bind approvals to scope, revision, instructions and CLI output. Installed
the shared pre-push guard after checking for custom hooks. Existing
hooks are preserved. The guard permits reviewed main creation or update
from the recorded tip. Worktrees without ./review fail closed.

Red steps included missing commands, acceptance of findings on successful
exit, stale approval after restart and rejected initial branch creation.
Focused tests passed after each correction. Setup with --parallel and
./verify full passed including 22 tooling tests after fixing policy YAML
formatting. Chromium and independent CI await their bootstrap tickets.
CLI help and the sanitized prior completion format informed simulations.
Fresh independent reviews, live CodeRabbit and integration remain pending.

Merged feature/development-workflow at 439ba33 into workflow/10 at
7c7c0e7 without conflicts. ./verify full passed all available checks,
including 25 tooling tests. ./review start retained the original ticket
base 3e58908 and recorded the advanced target tip 439ba33. Chromium and
independent CI await tickets 05 and 11. Fresh independent reviews and
live CodeRabbit remain pending with the coordinator before integration.

Independent review of bc47a10 found incomplete file coverage and mutable
target evidence (Spec) and Boolean receipt counts accepted as zero
(Standards). Focused tests reproduced each failure before its fix and
passed afterward. The review command now compares all reviewed paths
against the original diff, checks the receipt against a separate start
record across fast-forwards and compares JSON with type sensitivity.
A changed target tip blocks both review checks and pushes.
./verify fast tooling and ./verify full passed with 27 tooling tests.
Fresh independent reviews and live CLI verification remain pending.

Merged feature/development-workflow at f9b6ae7 without conflicts in
8d132a3. ./setup --parallel and ./verify full passed, including desktop
and mobile Chromium and 38 tooling tests. npm reported one moderate
vulnerability during setup. ./review start retained base 3e58908 and
recorded target f9b6ae7. Fresh independent reviews and live CodeRabbit
remain pending with the coordinator.

Standards and Spec reported zero findings at 3eeb93c. Live CodeRabbit
blocked approval with 11 findings. The original base remains 3e58908.
Focused tests reproduced a lost startup port race, in-place port file
writes and private Cargo diagnostics in browser failure output. All
passed after bounded retries, atomic replacement and sanitized errors.
Every simulated rejection now starts with a verified approval and
passes the revocation check. Setup already preceded lock creation.
Documented the handle lifetime, clarified that reviewer warnings block
approval and corrected Markdown headings.

Open dependency follow-up for the workflow coordinator. npm audit
reported moderate [GHSA-rfgr-cjwv-66j6](https://github.com/advisories/GHSA-rfgr-cjwv-66j6)
in semver 7.8.5 via nodemon 3.1.11. Evaluate a separate lockfile
update to 7.8.6 or later and repeat npm audit and full verification.
No dependency changes in this correction.

./verify full passed, including both Chromium viewports and 40 tooling
tests. Fresh independent reviews and live CodeRabbit remain pending.

Compatibility review found two Python 3.10 APIs in fd54acb. Removed the
strict zip keyword in dev and used os.link for the port test. Checked
changed scripts and tooling against the Python 3.9 grammar and inspected
API use. Python 3.9 was unavailable for runtime testing. ./verify full
passed on Python 3.14 including both Chromium sizes and 40 tooling tests.
Fresh independent reviews and live CodeRabbit remain pending.

Merged feature/development-workflow at f16bd11 into workflow/10 at
580fcb9. Checked that isolated shutdown cleanup, bounded collision
retries, atomic port updates, private file and browser diagnostic
protection and Cargo artifact selection survived the merge. ./verify full
passed both Chromium viewports and 41 tooling tests. All five native
deployment probes passed. Production files are unchanged from ticket 07.
Review retains original base 3e58908 against target f16bd11. Fresh
independent reviews and live CodeRabbit remain pending with the coordinator.

Merged feature/development-workflow at 2c31701 into workflow/10 at
950e983. The merged trial patch matches the incoming change, including
the shared loopback identity and browser shutdown helper. ./verify full
passed both Chromium viewports and 47 tooling tests. All five native
deployment probes passed. Review retains original base 3e58908 against
target 2c31701. Fresh independent reviews and live CodeRabbit remain pending.

Standards reported zero findings at 5d1a3f0. Spec found that malformed
baseBranch and expectedDuration fields could pass review. Four focused
cases reproduced acceptance of objects, including a nested warning, and
blank strings. All context values must now be nonblank strings, consistent
with the observed CLI format. The focused test passed and verified that
each rejection revokes prior approval. ./verify full passed both Chromium
viewports and 47 tooling tests. All five native deployment probes passed.
Fresh independent reviews and live CodeRabbit remain pending.

Standards and Spec each reported zero findings at 875f2f8. The live
CodeRabbit gate blocked on two comments. Its status comment confirmed
that claimed is appropriate. Per the local tracker and workflow spec,
keep the ticket claimed through verified integration. The independent
review sequence, CLI and hook exercises and simulated rejection cases
are verified. Any finding blocks approval, even a disputed one. The
live clean receipt is still pending.

The image had no application command. Direct startup exited zero without
checking the key, and the focused Compose probe failed on the command
override. The image now runs the existing key check and migration script
by default with production privacy and SQLite settings. Compose inherits
the command. All five native deployment probes passed, including malformed
key and corrupt database rejection. ./verify full passed both Chromium
viewports and 47 tooling tests.

Built the image locally. Direct startup without a key exited 1. With a
generated key the app migrated SQLite as UID 10001 and passed health
checks. A disposable loopback Compose installation passed both Chromium
viewports and retained a synthetic volume marker after forced replacement.
Synthetic query markers stayed out of direct and Compose logs. Removed
disposable containers, image, network and volume. Fresh independent
reviews and live CodeRabbit remain pending.

Standards and Spec reported zero findings at a2c7649. The target advanced
to 7598bca before live review. Merged it at e0d0bd1 without conflicts.
The image command runs the unchanged recovery entrypoint and acquires
the volume lock before migration. All four disposable Docker recovery
tests passed on the rebuilt image, including refusal of backup and
restore while serving. ./verify full passed both Chromium viewports and
48 tooling tests. All five native deployment probes passed. Review retains
base 3e58908. Fresh independent reviews and live CodeRabbit remain pending.

Standards and Spec each reported zero findings at 19dd69b. CodeRabbit
returned an incomplete gate with five findings and one unverified
question. Confirmed restore is a mode 120000 symlink to backup. The
invoked filename selects restore or confirmed replacement and both
paths restored synthetic data in disposable Docker volumes.

Documented why Compose owns readiness. Compose probes every two seconds
during startup, but a 16-second simulated startup reproduced premature
failure. Recovery now allows the startup period and a regular probe.
All four Docker recovery tests passed. Trial tests reproduced corrupt
model startup failures and shutdown timeouts hiding earlier assertions.
They passed after normalizing saved selections, defaulting invalid models
to Sunset and killing stalled trial process groups during test cleanup.
Browser rejection cases now check specific diagnostics and no traceback.
The loopback test required the npm stub to record BROWSER_TEST_URL.
This keeps URLs out of command logs while proving forwarding.

./verify fast tooling and ./verify full passed, including 51 tooling
tests and both Chromium sizes. All five native deployment probes passed.
Target 7598bca is already included. Fresh independent reviews and live
CodeRabbit remain pending against the original base 3e58908.

Merged feature/development-workflow at 67d4ae3 into workflow/10 at
67da800 without conflicts. Checked that ticket 09's lifecycle runner
retains the slow-start recovery case and browser diagnostics.
./verify full passed both Chromium sizes and 53 tooling tests.
./verify docker passed 3 lifecycle, 5 deployment and 6 recovery tests,
including an uncached image build and disposable upgrade rehearsal.
Review retains base 3e58908. Fresh independent reviews and live
CodeRabbit remain pending.

Standards and Spec reported zero findings at 2d0885e. Live CodeRabbit
returned an incomplete gate with three findings and two questions.
Replayed private successful review streams for 30567d7 and 1426176
through validate against their original Git diffs. Both matched the
fixture schema with heartbeat progress and complete reviewedFiles
lists (6 and 17 paths). No separate status event appeared. The local
CLI reports 1.20261221.1. The captures do not encode a CLI version.
Kept strict validation and the existing rejection coverage.

The installed Vite Plus launcher uses in-process dev on its main thread.
A synthetic worker launcher still reproduced the general shutdown gap.
A descendant ignored SIGTERM and retained its listener after the launcher
exited. The focused test passed after dev checked the whole process
group and escalated after a shared two-second grace period.

Missing public/build produced a traceback and discarded the previous
trial build. Trial now checks before copying and points to ./setup.
Nested storage and target source modules returned 403. Root-scoped
Vite exclusions now allow those modules while protecting private files.
Focused tests passed for all three cases. Renamed the SQLite rollback
test and documented its two-connection scope. The application performs
migrations and the fixture checks SQLite locking directly.

./verify full passed both Chromium sizes and 56 tooling tests.
./verify docker passed 3 lifecycle, 5 deployment and 6 recovery tests
with an uncached build. Target 67d4ae3 remains current. Fresh independent
reviews and live CodeRabbit remain pending against base 3e58908.

Merged feature/development-workflow at 5f09f2a into workflow/10 at
61be674 without conflicts. The CI instructions and SQLite test scope
both survived the README merge. ./verify full passed 63 tooling tests
and both Chromium sizes. ./verify docker passed 3 lifecycle, 5 deployment
and 6 recovery tests with an uncached build. Run independent ticket CI
on the committed candidate and bind its receipt to target 5f09f2a.
Fresh independent reviews and live CodeRabbit remain pending against
the original base 3e58908.

Independent CI run and check passed for 1c5404f against 5f09f2a,
including full and Docker verification. Ticket 14 review identified
that a mutable push source could select another revision after checks.
A dry run to a temporary local bare repository reproduced rejection of
a pinned full SHA. The guard now requires that exact source SHA and its
resolved commit to match reviewed local main HEAD. Remote main creation,
the reviewed remote tip and existing receipt checks remain enforced.
The skill uses a braced SHA refspec compatible with zsh.

Focused tests passed for pinned publication, rejected symbolic and
abbreviated sources, local main advancing after approval and altered
target evidence. No remote publication occurred. ./verify full passed
both Chromium sizes and 64 tooling tests. Repeat independent CI on this
commit before fresh reviews against the original base 3e58908.

Independent CI run and check passed full and Docker for 3deb7d8
against 5f09f2a. Merged feature/development-workflow at 98f7590 into
workflow/10 at 66c4590 without conflicts. The publication procedure
and guard both require the verified full SHA as the push source.
./verify full passed both Chromium sizes and 67 tooling tests.
./verify docker passed 3 lifecycle, 5 deployment and 6 recovery tests
with an uncached build. Repeat independent CI on the committed candidate.
Fresh reviews retain the original base 3e58908.

Spec reported zero findings at 6f8c7da. Standards found that a late
success could restore approval after a restart and a failed review of
the same commit. A synthetic CLI reproduced the false approval. The
focused test now passes. A lock in the common Git directory protects
review state across worktrees. Each run reserves a new attempt before
calling the CLI. A restart or newer attempt prevents an older result
from replacing the current log or receipt.

./verify full passed both Chromium sizes and 68 tooling tests. The
focused test passed again after moving receipt removal ahead of token
storage and bounding test command duration. Repeat independent CI and
fresh reviews against base 3e58908 before integration.

Independent CI run and check passed full and Docker for ed2b92d.
Standards and Spec each reported zero findings. Live CodeRabbit was
incomplete with 15 findings and a question about restore dispatch.

Reproduced a terminal hangup leaving development children alive and a
killed trial launcher allowing reset while still serving. The focused
tests passed after handling SIGHUP in dev and inheriting the trial lock
in the app. Shutdown tests await worker and listener markers, require
clean exits and preserve the original failure during cleanup.

Reproduced Vite watching private directories in a checkout with
parentheses. The watcher now compares literal root paths. Tests cover
nested source directories and deny synthetic private markers through
direct, raw and absolute file requests. Reproduced an inherited Git
signing setting blocking synthetic commits, missing default Docker
configuration in independent CI and a stale receipt hiding a valid one.
Focused tests passed. CI forwards client configuration only to Docker.
The guard still requires one fully matching approval. Strengthened checks
for target movement, stale browser URLs and otherwise valid completion
streams with stderr or a nonzero exit.

The original symlink selected restore correctly. Separate executable
entrypoints now explicitly choose backup or restore in maintenance.py.
Added this shared module to the Docker selection test after reproducing
a skipped Docker check. The old replacement fixture failed the WAL
precondition. A stopped synthetic writer now leaves a committed change
outside the main SQLite file. Confirmed replacement preserves it in the
rollback archive. Both replacement and empty-volume restore passed.

Kept the existing stop-on-failure policy. Automatic restart would change
operator control after migration failures and host reboots. Documented
manual restart. ./verify full passed 72 tooling tests and both Chromium
sizes.

./verify docker passed 3 lifecycle, 5 deployment and 6 recovery tests,
including the uncached build. Repeat independent CI on the committed
candidate. Fresh reviews retain the original base 3e58908.

Independent CI passed at 322ac09 against 98f7590. Standards and Spec
each reported zero findings. Live CodeRabbit was incomplete with 12
findings and two unverified questions. The entrypoint takes an exclusive
lock on storage/app before migration and retains descriptor 9 through
exec. Compose mounts the same volume that maintenance locks at /data.
Laravel Rust 0.4.0 foundation/commands.rs reads an empty string when
neither environment file exists. In a fresh temporary directory the
installed application generated its key and ran all four migrations.

An unrelated database with migration rows passed confirmed replacement.
Backup and restore now check a nonempty ordered prefix of this release's
migration names and corresponding baseline tables. A synthetic rollback
reproduced rejection of newer live data by an older checkout. Only the
preserved rollback snapshot permits later migrations. The native retry
passed. The recovery tests also compare archive bytes after refusal and
check a restored earlier schema by migrating it forward.

Reproduced deletion through an ancestor link and redirected asset copies.
Trial rejects links before following them. Focused tests passed after
sanitizing trial build and storage errors, distinguishing private browser
preparation failures and reporting malformed target URLs separately.
A rejecting global Git hook broke fixture commits before CI tests ran.
The same fixture passed with Git configuration isolated.

Local YAML checks failed on enabled-by-default hosted review and Docker
skipped on pull requests. Both passed after disabling automatic hosted
CodeRabbit and running Docker on pull requests as well as main pushes.
No hosted run was initiated. A simulated Compose failure omitted its
subcommand and had no timeout. The probe now reports the action and
bounds commands, allowing longer for builds.

SIGTERM left a disposable Compose installation behind. Removed that
fixture and repeated interruption with SIGINT and SIGTERM. Both now
exit unsuccessfully and clean up the test installation. Full verification
passed both Chromium sizes and 79 tooling tests. Docker passed 3 lifecycle,
5 deployment and 7 recovery tests with an uncached build. Repeat CI and
fresh independent reviews before live review against base 3e58908.

Independent CI run and check passed full and Docker at d945f6c. Spec
reported zero findings. Standards found that Git environment settings
could still redirect fixture indexes and force signing. A regression
test reproduced an external index write and a rejected signed commit.
Both CI and review fixtures now strip inherited Git variables and
disable global and system Git configuration. The focused test and
pinned publication test passed. Production hook behavior is unchanged.

Full verification passed 80 tooling tests and both Chromium sizes.
Docker passed 3 lifecycle, 5 deployment and 7 recovery tests, including
the uncached build. The surrounding shell failed assigning a read-only
status variable after both suites completed. Checked their separate
logs for all results. Repeat CI and reviews against base 3e58908.

Independent CI run and check passed full and Docker at 12dfd9e.
Standards and Spec both reported zero findings. Live CodeRabbit was
incomplete with six findings and two unverified questions.

Laravel Rust core 0.4.0 config/env.rs collects process variables first
and fills missing keys from dotenv. After building, dev calls setup's
configure_checkout before launching the web server, queue worker or
Vite. This removes APP_KEY and pins the base path and both SQLite URLs.
The checkout probe passed with a malformed inherited key and both
database URLs pointing to another synthetic database, which stayed intact.

Seven local CLI streams had 109 reviewing heartbeats and no separate
status event. The installed 1.20261221.1 agent emitter includes phase,
status and a trimmed message when progress carries a message. The
[agent output contract](https://docs.coderabbit.ai/cli/agent-mode)
also identifies skipped reviews. Focused tests reproduced rejection of
benign progress. The validator now accepts exact tuples using the
installed phase mapping and known progress labels. Skips, errors,
unknown messages, extra fields, warnings and usage notices block.
The strict complete event and file coverage checks remain unchanged.

Reproduced a Vite exit reported as dev and a second interrupt leaving a
worker listener open. Focused tests passed after naming the process and
ignoring repeated signals through bounded cleanup. CI left its checkout
and a listening descendant after hangup and termination. Both tests
passed with separate process groups, a grace period and escalation.
An interrupted lifecycle test continued into Docker commands before
the signal fix. A synthetic Docker probe now confirms it stops the suite.

The operator chose unless-stopped, accepting automatic retries after
startup failures. Updated the deployment decision, spec and runbook.
Resolved Compose configuration lacked a restart policy before this
change. The new setting passed verification. A disposable installation
with a malformed key retried at least twice without becoming healthy.
Manual stop ended the retries. Native invalid key and failed migration
checks still require exit before serving.

Full verification passed both Chromium sizes and 83 tooling tests.
Docker passed 4 lifecycle, 5 deployment and 7 recovery tests with an
uncached build. After the server process exited, Docker restarted it
and restored healthy status with synthetic rows intact. Manual stops,
replacement, backup and restoration passed. Repeat independent CI and
fresh reviews against original base 3e58908 before integration.

Independent CI passed full and Docker for 534a963. The receipt check
refused the edited CI command during corrections and passed in a clean
disposable worktree at 534a963. Standards and Spec both found cancellation
could leave detached tooling servers running. Spec also found a race
between spawning and registering development children.

A synthetic tooling test started a detached listener. Terminating CI
skipped its cleanup. The focused retry now passes. The runner requests
unittest stop after the current test, runs registered cleanups and fails
verification. CI allows 90 seconds for full verification to unwind.
The test verifies the listener closes, a later test never starts and
no receipt passes. A signal delivered before Popen returned also left a
listening child behind. Development signals now request shutdown without
interrupting registration, blocking signals in children or aborting cleanup.
Both the early and repeated signal tests passed.

Full verification passed both Chromium sizes and 85 tooling tests.
Docker passed 4 lifecycle, 5 deployment and 7 recovery tests with an
uncached build. Repeat CI and fresh reviews against original base 3e58908.

Independent CI run and check passed full and Docker for 24be1a3.
Fresh reviews found two more cancellation windows. Trial could exit
before registering its server cleanup. A signal during Compose down
could interrupt the cleanup after unittest removed it from its queue.

The shared delayed launch fixture reproduced a retained trial lock
after SIGINT or SIGTERM during serving and SIGTERM during migration.
Probes also reproduced orphaned setup and browser servers, a native
deployment server and a lifecycle browser launcher. Focused retries
passed after deferring signal delivery through child registration
and shutdown. The trial finishes each bounded preparation command
before handling cancellation. Signal masks remain unchanged in children.

A simulated interrupted Compose down failed to retry. The focused test
passed after deferring interrupts throughout registered cleanup, running
teardown in its own session and retrying failed cleanup once. The
standalone recovery container launch also protects registration of its
removal. A simultaneous signal and failing configuration command let a
later deployment test run. Replaying pending signals even on exceptions
stopped the suite in the repeated probe.

Full verification passed both Chromium sizes and 88 tooling tests.
Docker passed 4 lifecycle, 5 deployment and 7 recovery tests with an
uncached build. Repeat CI and fresh reviews against original base 3e58908.

Independent CI passed full and Docker for ce17eec. The check refused
the edited CI command during corrections. Checked the receipt in a clean
detached worktree at ce17eec. Standards reproduced an inherited browser
URL bypassing disposable server startup. The focused test failed with
a synthetic override before clearing it and passed afterward. Spec found
that CI could nest a disposable clone under the source worktree.

Real Cargo tried to use a missing compiler from an uncommitted parent
configuration with TMPDIR, TEMP or TMP pointing inside the worktree and
with an external temporary directory under similar configuration. Each
case passed after CI selected a writable location outside the worktree
without ancestor Cargo configuration. Documented the fallback paths.

Full verification passed both Chromium sizes and 89 tooling tests with
the synthetic browser URL override set. An uncached Compose build exited
1 without diagnostic detail. An unchanged retry passed 4 lifecycle,
5 deployment and 7 recovery tests. Repeat independent CI and reviews
against original base 3e58908.

Independent CI and receipt verification passed full and Docker for
9fc3ef7. Standards and Spec each reported zero findings. Live CodeRabbit
was incomplete with four findings and a file coverage question.

The private completion listed exactly the 57 paths from the original
base using git diff --no-renames, including package-lock.json. This
confirms lockfile coverage for that run. Synthetic CLI tests checked
a rename, an SVG and a lockfile. Omitting either rename path, the
asset or the lockfile revoked approval. Kept exact matching. No
additional live review was run to probe other path combinations.

The review command accepted production.env, a mixed-case nested
environment file and a suffixed environment file. Focused tests passed
after broadening the sensitive basename check while preserving the
.env.example exception. A supplied browser URL left Node running when
the runner alone received SIGTERM or SIGHUP. Both tests passed with
handlers installed before URL selection and cleanup registered during
spawn for either journey.

Fault injection in disposable CI and development fixtures reproduced
two surviving listeners after checkout removal and three surviving
process groups after a zero launcher exit. Repeated probes still
detected the simulated shutdown regressions and left no listeners or
groups behind after the assertions. Extended unconditional cleanup to
the related detached listener, repeated signal and stalled launcher
tests. All four focused shutdown tests passed.

Full verification passed both Chromium sizes and 92 tooling tests.
Docker passed 4 lifecycle, 5 deployment and 7 recovery tests with an
uncached build. Repeat CI and fresh reviews against original base 3e58908.

Independent CI and receipt verification passed full and Docker at
ea54ad1. Spec reported zero findings. Standards found that recursive
resource exceptions could include ignored private files in Docker builds.

A scratch image copied a synthetic context through the project ignore
rules. The export contained 13 unintended files, including the synthetic
resources/views/.env.production marker. Restricting resource inputs
and excluding sensitive compound filenames still allowed a TypeScript
file inside a nested .env directory. The repeated export now contains
exactly the expected inputs. The runtime image copies only app.html
from views. Documented where to register future templates and assets.

Full verification passed both Chromium sizes and 92 tooling tests.
Docker passed 5 lifecycle, 5 deployment and 7 recovery tests with an
uncached build and runtime view inspection. Repeat CI and reviews
against original base 3e58908.

Integrated fffa08a5a53f735285af0c8754ac1e25b5d5f736 into
feature/development-workflow by fast-forward from 98f7590. Full verification
and disposable ticket CI passed with 92 tooling tests, both Chromium sizes
and 17 Docker tests. Independent Standards and Spec reviews each reported
zero findings. Live CodeRabbit reported zero findings against original
base 3e58908. Under the integration lock, the CI and review receipts
matched the candidate and target before integration. The review receipt
also passed in the destination before this tracker update.

Verified the local review skill, concurrent independent reviews, pinned
context and committed review policy. Synthetic tests covered disputed,
incomplete, warning, quota, malformed, stale and tampered results, hook
preservation and rejection of unreviewed revisions. The live CLI passed
on the synthetic project change. No automatic credit purchase is enabled.
