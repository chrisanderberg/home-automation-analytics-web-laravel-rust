# 13: Safe worktree retirement

**What to build:** Release disk space after successful integration while preserving unfinished work.

Blocked by: 02, 12

Status: claimed

- [x] Identify agent-created worktrees and verify integration and retention of required receipts before cleanup.
- [x] Preserve operator worktrees, active trials, uncommitted work and unique unpublished commits. Explain skipped cleanup.
- [x] Stop only owned processes and remove eligible local artifacts. Demonstrate that another worktree and trial remain usable.

## Comments

Claimed workflow/13 from f91545e. Test through the integration CLI and observable Git worktree, process, trial and receipt state in disposable repositories.

The coordinator opts disposable linked sources in after setup with
`./integrate --register-agent`. The checkout-specific Git marker records
branch, path and filesystem metadata, without reading local configuration
or database contents. Successful ticket integration rechecks the destination,
shared evidence and source under the integration lock before invoking
non-forced Git removal. Preserve the branch and retain main candidates
through the authorized push. Active launchers keep their checkout and
remain responsible for stopping their own processes. Manual changes bypass
the integration lock, so leave both checkouts alone during integration.

Red then green in disposable repositories. Missing registration, lost
ignored notes, ambiguous trial and development skips, lost detached history,
a nested checkout under build output and new local configuration each
failed before the corresponding guard. Checked receipt retention and
revocation, unregistered ownership and a live synthetic trial returning
HTTP 200 after retirement alongside a usable operator checkout.

./setup --parallel and ./verify full passed, including 107 tooling tests.
Independent committed CI, reviews and integration remain pending.
