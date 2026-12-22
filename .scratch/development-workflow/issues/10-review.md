# 10: Project review skill and CodeRabbit enforcement

**What to build:** Make review reproducible and reject pushes with stale or missing approval evidence.

Blocked by: 01

Status: ready-for-agent

- [ ] Compose a local skill with the upstream review skill. Run separate fresh Standards and Spec reviewers concurrently before CodeRabbit.
- [ ] Pin the original base and context. Run fresh committed reviews with the assertive project policy and record local receipts.
- [ ] Test clean, disputed, incomplete, warning, quota, malformed, stale and tampered results. Require zero findings and never buy credits automatically.
- [ ] Exercise the real CLI on a suitable synthetic change. Install a pre-push guard safely and reject unreviewed revisions without overwriting existing hooks.

## Comments
