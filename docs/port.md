# Porting Home Automation Analytics

The Rust application supports experiment management, authenticated discovery
and ingestion, evidence management, rankings, comparison and CSV export. It uses a local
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

Rust extends the Go reference with CSV export, single-variant rankings and
two-variant comparisons. See the [analytics spec](../.scratch/analytics-and-reporting/spec.md)
and [operator walkthrough](trial.md#analytics-walkthrough). Preserve the distinction
between a pair with no evidence and one with insufficient evidence to rank.

## Agreed approach

Follow the [development workflow](adr/0001-development-workflow.md),
[deployment decision](adr/0002-deployment.md) and [porting strategy](adr/0003-porting-strategy.md).
For changes to ported behavior, check the Rust specs for
[experiment definitions](../.scratch/experiment-definitions/spec.md) and
[evidence ingestion](../.scratch/evidence-ingestion/spec.md).

Start with an empty Rust database. Use Go's `POST /api/discovery/controls`,
`POST /api/discovery/definitions` and `POST /api/evidence` as references.
No clients depend on the unfinished Go API. Rust may improve the contract
where useful. Document differences in the relevant feature spec and test
the agreed domain outcomes. A fresh installation requires discovery of its own
identifiers. Read the Go implementation and walkthrough to plan equivalent Rust
features. Cover retries after resets, concurrent submissions, archival, name
reuse, malformed input and overflow in Rust against the approved specification.
No Go execution, comparison tests or parity report are required.

[setup]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/setup
[workflow]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/development-workflow
[definitions]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/experiment-definitions
[evidence]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/tree/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/evidence-ingestion
[readme]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/blob/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/README.md
[adr]: https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/blob/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/docs/adr/0001-isolated-test-driven-development.md
