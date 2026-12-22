# 13: Safe worktree retirement

**What to build:** Release disk space after successful integration while preserving unfinished work.

Blocked by: 02, 12

Status: ready-for-agent

- [ ] Identify agent-created worktrees and verify integration and retention of required receipts before cleanup.
- [ ] Preserve operator worktrees, active trials, uncommitted work and unique unpublished commits. Explain skipped cleanup.
- [ ] Stop only owned processes and remove eligible local artifacts. Demonstrate that another worktree and trial remain usable.

## Comments
