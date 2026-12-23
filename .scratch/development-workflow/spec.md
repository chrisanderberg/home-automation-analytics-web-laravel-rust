# Development workflow and operator acceptance

Status: ready-for-agent

## Problem Statement

I need to run several Rust tasks on one mini PC without one agent changing my trial data or blocking another build. Before accepting a feature I want to try the exact revision that passed review and know that I can recover the installation after an upgrade.

## Solution

Give operators and agents the same repeatable native setup. Assemble verified tickets locally, rehearse a feature in a resettable trial and publish accepted changes after explicit merge authorization. Introduce each check as soon as it works. Prove the process with an interactive landing page before porting experiment management.

## User Stories

1. As a developer, I want one setup command so that a fresh worktree runs without manual reconstruction.
2. As a developer, I want safe reruns so that setup preserves my key and data.
3. As an agent, I want isolated incremental builds so that concurrent builds can progress independently.
4. As an operator, I want distinct local URLs and sessions so that I can compare two candidates.
5. As a developer, I want focused feedback so that I can see each intended failure before implementing a behavior.
6. As a reviewer, I want reproducible full checks so that omissions remain visible.
7. As a developer, I want real SQLite contention tests so that transaction behavior survives concurrent access.
8. As an operator, I want keyboard and mobile coverage so that I can use the app on different devices.
9. As an operator, I want a clearly marked synthetic trial so that I know which data I am editing.
10. As an operator, I want to reset a trial so that I can repeat an experiment.
11. As an operator, I want optional protected LAN access so that I can try a feature from another device.
12. As a maintainer, I want a fixed review baseline so that corrections cannot hide earlier changes.
13. As a maintainer, I want independent reviews of intent and implementation so that both get attention.
14. As an operator, I want review failures to remain visible so that missing results cannot imply approval.
15. As an operator, I want explicit control over review spending so that exhausted quotas incur no surprise fees.
16. As a developer, I want clean local CI so that unpublished changes can be verified independently.
17. As an integrator, I want serialized merges so that concurrent tickets cannot invalidate each other's checks silently.
18. As an operator, I want a stable main branch so that I decide which revision becomes the baseline.
19. As an operator, I want hosted verification after publication so that I can identify environment-specific failures.
20. As a maintainer, I want durable ticket history so that a new thread can resume work.
21. As a developer, I want safe cleanup so that completed builds release disk space without losing work.
22. As a household operator, I want one persistent container installation so that upgrades preserve accumulated evidence.
23. As a household operator, I want verified backups so that a failed upgrade is recoverable.
24. As a household operator, I want private diagnostics so that troubleshooting does not disclose observations.
25. As an operator, I want to explore a lighting example so that I can judge the workflow before analytics development begins.

## Implementation Decisions

### Ownership and scope

Use interactive grilling for scope and acceptance. After approval, the coordinator owns planning, dependency tracking, integration, progress reports, verification and trial preparation. Default to autonomous execution with up to three concurrent implementation agents on independent, unblocked tickets. Respect shared files and resource limits. The operator may request closer collaboration.

Claim each ticket before starting in a fresh worktree. Use vertical slices wherever practical. Resolve routine implementation choices, test failures, conflicts and valid findings independently. Escalate unresolved blockers, changes to domain meaning, unapproved behavior, compatibility, privacy, architecture, operational dependencies and costs. Continue unrelated eligible work during a block.

Record status, implementation summary, checked criteria, red and green results, significant decisions, review outcomes, outstanding issues and integration revision in the tracker. Record the integrated SHA in a subsequent progress entry so updating history never changes the reviewed candidate. Keep raw logs local. Close only after verified acceptance criteria.

### Local development

Provide setup, dev, verify, trial, backup, restore, review, ci and integrate commands. Use the existing Rust and frontend lockfiles. Keep keys, environment, SQLite storage, dependencies, assets, logs, workers, session cookies and build outputs isolated. Share downloaded Cargo dependencies only across development builds. Default to six configurable compilation jobs per worktree during parallel development and normal Cargo defaults for a solo build.

Allocate and display application and Vite URLs, reuse free assignments and recover from collisions. Keep development on loopback. Offer explicit protected LAN access for trials. Use three independent data lifecycles: persistent development, disposable tests and resettable trials retained until retirement. Use deterministic synthetic data throughout, including examples, screenshots, diagnostics and agent context.

### Review and integration

Use a repository-specific review skill with the upstream code-review skill unchanged. Pin the starting commit, target, scope and instruction sources. Review the entire change from that base on every correction. Run independent Standards and Spec agents concurrently in fresh contexts. Resolve findings before a fresh committed CodeRabbit review. Supply relevant project guidance, glossary, decisions, spec and tickets. Use an assertive profile covering Laravel Rust, scope, domain rules, privacy, SQLite, evidence integrity, statistics and tests.

Require successful, explicit, warning-free completion with zero findings at every severity. Challenge questionable findings with evidence and escalate persistent disputes to the operator. No autonomous waivers or extra paid credits. Incomplete output, connectivity problems and quota exhaustion leave review pending. Never send credentials, household information, request payloads or databases. Keep raw results private outside version control.

Prefer Python for portable repository automation. Provide review start, run and check operations. Bind local evidence to original base, candidate commit and tree, target, classification, instruction fingerprints, completion, finding count and output digest. Reject dirty or changed checkouts, stale evidence, modified logs and mismatched scope. Guard integration and pre-push. Preserve evidence across a verified fast-forward without letting a ticket receipt certify a feature.

Verify each ticket before integration into its feature branch. Repeat the full process on the assembled feature. Small standalone tickets may target main directly with all feature checks. Serialize integrations under a repository-wide lock. If the destination advances, incorporate the new tip, resolve conflicts and repeat verification and reviews before integrating. A verified ticket may enter the feature branch autonomously.

Freeze the verified feature for a user-facing trial. Supply its URL, instructions, expected results and reset steps. Repeat review, verification and trial after feedback changes. Require operator acceptance for user-facing features and separate authorization for every main merge. Push authorized main merges and monitor GitHub Actions. Keep intermediate branches local unless explicitly requested. Report hosted failures and investigate without silently changing main. Production deployment requires separate authorization.

Retire integrated agent worktrees automatically only when safe. Protect active trials, operator worktrees, uncommitted work and unique unpublished commits.

### Deployment

Follow the [deployment decision](../../docs/adr/0002-deployment.md). Build locally with Compose. Use one non-root application container and persistent SQLite volume. Supply secrets at runtime, run migrations before traffic and exit before serving on failure. Use Compose `unless-stopped` to retry after failures and restart after host reboots while respecting manual stops. Disable production debug output, request logging and external telemetry. Protect remote access and require installation-specific API credentials for external systems when ingestion arrives.

Provide consistent backup and tested recovery with explicit confirmation before replacing production data. Separate the application key from volume backups and document how to retain both.

## Testing Decisions

Test observable outcomes. Start with a failing test for one behavior, implement the minimum to pass and refactor. Use the existing Laravel HTTP tests as the default boundary and the Go workflow as prior art for disposable environments.

| Level | When | Evidence |
| --- | --- | --- |
| Focused | Each red and green step | One test or narrow group, including individual browser journeys |
| Fast | Each completed behavior | Affected tests, formatting, linting and type checks |
| Full | Before review and integration | Rust tests, formatting, strict Clippy, frontend checks and production build, Chromium and tooling suites |
| Docker | Deployment changes and every main candidate | Clean build, migration, browser journey, privacy, replacement, persistence and recovery |

Independent local CI repeats setup, full and applicable Docker checks from committed content in a disposable environment. Hosted verification follows publication. Neither repeats CodeRabbit. Keep existing checks active during bootstrap, report missing capabilities and enforce each new check once operational.

- Exercise setup from fresh and populated worktrees, two simultaneous instances, occupied ports and cleanup. Observe URLs, cookie isolation, data and exit status.
- Use in-memory SQLite for routine HTTP tests and temporary files for locks, rollback, concurrency and restart behavior. Check that tests leave trials and development untouched.
- Run Playwright with Chromium at desktop and mobile widths. Exercise keyboard navigation, validation, recovery and visible outcomes as features arrive. Reuse journeys against Docker.
- Test review and integration with simulated results, disposable Git histories and real CLI confirmation. Include stale evidence, racing integrations and failure propagation.
- Verify Docker startup, health, safe defaults, persistent state across replacement, backup integrity and restoration. Check for synthetic markers in logs and dispose of resources.
- Test future calculations directly using hand-worked examples, edge cases and generated properties. Cover probability bounds, equivalent rates, consistent time-unit changes, ties, exclusions and shared ranking populations. Use coverage diagnostically without a percentage gate.
- Finish with an operator trial of a lighting example that changes the definition of success. Automated checks establish behavior. The operator judges usefulness.

## Out of Scope

Porting substantive analytics features, migrating Go data, supporting multiple production databases or replicas, automated production deployment, registry publishing and additional browser engines are deferred. The [porting decision](../../docs/adr/0003-porting-strategy.md) governs later feature work.

## Further Notes

The approved ticket numbers link to the tracker. A ready ticket can start only after its blockers are resolved.

- [01: Repeatable worktree initialization](issues/01-setup.md)
- [02: Isolated development servers and automatic port allocation](issues/02-servers.md)
- [03: Focused, fast and full verification commands](issues/03-verification.md)
- [04: SQLite isolation and concurrency testing](issues/04-sqlite.md)
- [05: Playwright browser testing](issues/05-browser.md)
- [06: Resettable synthetic operator trials](issues/06-trial.md)
- [07: Production Docker and Compose deployment](issues/07-compose.md)
- [08: SQLite backup and restoration](issues/08-recovery.md)
- [09: Docker lifecycle and privacy verification](issues/09-lifecycle.md)
- [10: Project review skill and CodeRabbit enforcement](issues/10-review.md)
- [11: Independent local CI](issues/11-ci.md)
- [12: Serialized integration and verification enforcement](issues/12-integration.md)
- [13: Safe worktree retirement](issues/13-cleanup.md)
- [14: GitHub Actions and post-merge verification](issues/14-actions.md)
- [15: Interactive landing page and complete workflow rehearsal](issues/15-rehearsal.md)
