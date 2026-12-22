# Porting Home Automation Analytics

The Rust application currently serves the Laravel starter. It uses a local
SQLite file for development and an in-memory database for tests. See the
[README](../README.md) for setup and checks.

The [project goals](../PROJECT.md) and [glossary](../GLOSSARY.md) came from
the Go implementation at `4ed72a8`. Maintain them here as the Rust project
evolves. The operator chose Laravel for familiar conventions and native
builds. The earlier single-binary schedule analytics experiment is a separate
project.

## Finding the reference implementation

In the parent workspace, the sibling checkout is
`../home-automation-analytics-web-laravel-go`. From a separate worktree or
another machine, use the pinned links below. Each feature directory contains
its spec and ticket history.

| Reference | What to look for |
| --- | --- |
| [Setup][setup] | Original starter and review setup |
| [Development workflow][workflow] | Landing page rehearsal, worktree isolation and operator trials |
| [Experiment definitions][definitions] | Control creation, model and condition management, evaluation variants and archival |
| [Evidence ingestion][evidence] | Discovery, submission, duplicate handling, totals and resets |
| [Operator walkthrough][readme] | Synthetic requests, responses and expected results |

Use Go examples to identify observable behavior and edge cases. For example,
retrying a previously accepted contribution after a reset must leave the
totals at zero. Check the relevant Rust spec for the agreed scope. Raise
conflicts with the operator before changing a domain rule. Resolved Go
tickets describe work completed in Go. Track Rust acceptance separately in
the [local tracker](agents/issue-tracker.md).

CSV export, single-variant rankings and two-variant comparisons are planned
features beyond the reference implementation. Preserve the distinction
between a pair with no evidence and one with insufficient evidence to rank.

## Decisions for the Rust workflow

The [Go development decision][adr] records the reasons for isolated worktrees,
staged integration and operator trials. Revisit these questions when defining
the Rust workflow.

- Which Cargo artifacts can worktrees share while keeping each application's
  environment, database, ports and trial data isolated?
- Which browser, Docker and CI checks belong at each stage? How should
  CodeRabbit completion be verified for the revision under review?
- How should operator trials, acceptance and merge authorization work?
- Do existing clients require wire compatibility? Will an existing Go
  database ever need migration? Treat these as separate decisions.

Record agreed architectural decisions under `docs/adr/` following the
[domain guide](agents/domain.md).

[setup]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/setup
[workflow]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/development-workflow
[definitions]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/experiment-definitions
[evidence]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/evidence-ingestion
[readme]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/blob/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/README.md
[adr]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/blob/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/docs/adr/0001-isolated-test-driven-development.md
