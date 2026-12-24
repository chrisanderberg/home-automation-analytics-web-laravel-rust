# 12: Serialized integration and verification enforcement

**What to build:** Integrate only the reviewed and independently verified revision.

Blocked by: 10, 11

Status: claimed

- [ ] Use a clone-wide lock and recheck clean candidate, target tip, scope and review and CI evidence before fast-forwarding.
- [ ] Race two disposable integrations. Reject stale evidence and require verification and fresh review after incorporating target changes.
- [ ] Distinguish ticket and feature approval even at the same commit. Exercise the operator authorization boundary for main.
- [ ] Ensure review evidence remains verifiable from the destination through the authorized push before retiring the source worktree.

## Comments

Claimed in workflow/12 at 11bb320. Test the public ./integrate command against disposable linked Git worktrees with ./review and ./ci receipts.
