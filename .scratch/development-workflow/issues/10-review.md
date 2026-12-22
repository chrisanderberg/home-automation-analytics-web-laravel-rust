# 10: Project review skill and CodeRabbit enforcement

**What to build:** Make review reproducible and reject pushes with stale or missing approval evidence.

Blocked by: 01

Status: claimed

- [ ] Compose a local skill with the upstream review skill. Run separate fresh Standards and Spec reviewers concurrently before CodeRabbit.
- [ ] Pin the original base and context. Run fresh committed reviews with the assertive project policy and record local receipts.
- [ ] Test clean, disputed, incomplete, warning, quota, malformed, stale and tampered results. Require zero findings and never buy credits automatically.
- [ ] Exercise the real CLI on a suitable synthetic change. Install a pre-push guard safely and reject unreviewed revisions without overwriting existing hooks.

## Comments

Claimed on workflow/10 from 3e58908. Test the review command and Git pre-push hook in disposable histories with simulated CLI output.
