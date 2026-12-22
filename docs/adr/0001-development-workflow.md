# Integrate verified work locally and reserve main for accepted changes

Independent agents need short feedback cycles while the operator needs a stable application to try. Develop approved tickets test-first in isolated worktrees, integrate them serially into a feature branch and review the assembled feature again. A standalone ticket can target main directly with all feature checks.

## Consequences

- Share downloaded dependencies and keep compilation output local to avoid build locks. The extra disk usage buys independent builds. Reconsider compiler caching only after measuring contention and rebuild costs.
- Run independent clean local CI before integration. GitHub Actions verifies published commits afterward. This keeps unfinished work local and gives the operator a tested revision before publication.
- Review against a fixed starting point. Independent Standards and Spec reviews precede a fresh CodeRabbit review. Keep enforcement in this repository so updating the upstream skill leaves the project's requirements intact.
- The operator accepts user-facing changes and separately authorizes each main merge. Automation may integrate verified tickets, push authorized merges and monitor hosted checks. Production deployment requires a separate decision.

The [workflow specification](../../.scratch/development-workflow/spec.md) defines the checks and their rollout.
