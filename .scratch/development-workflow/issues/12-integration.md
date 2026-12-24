# 12: Serialized integration and verification enforcement

**What to build:** Integrate only the reviewed and independently verified revision.

Blocked by: 10, 11

Status: resolved

- [x] Use a clone-wide lock and recheck clean candidate, target tip, scope and review and CI evidence before fast-forwarding.
- [x] Race two disposable integrations. Reject stale evidence and require verification and fresh review after incorporating target changes.
- [x] Distinguish ticket and feature approval even at the same commit. Exercise the operator authorization boundary for main.
- [x] Ensure review evidence remains verifiable from the destination through the authorized push before retiring the source worktree.

## Comments

Claimed in workflow/12 at 11bb320. Test the public ./integrate command against disposable linked Git worktrees with ./review and ./ci receipts.

Implemented ./integrate for a full candidate SHA and linked destination.
The common Git lock protects both receipt checks, the fast-forward and
destination review from competing integrations and receipt revocation.
Main requires a separate coordinator attestation of operator authorization
for the exact SHA. Manual Git commands remain outside the lock.

Red checks exposed the missing command, a dirty destination advancing
before rejection, unsupported main authorization, receipt restarts during
integration and execution of dirty check commands. All five focused tests
passed after corrections. Disposable worktrees raced, incorporated the
winner and repeated verification and review. A feature at the same SHA
needed fresh receipts before an authorized synthetic main merge and
guarded push to a local bare repository.

./setup --parallel passed with HTTP 200. npm reported one moderate and
one high vulnerability. ./verify full passed including Chromium and 97
tooling tests. Committed CI, independent reviews, CodeRabbit and actual
integration remain pending with the coordinator.

CI passed on ec84f42 and Standards reported zero findings. Spec review
identified a moving base when --base names the destination branch. The
regression test reproduced a failed receipt check after fast-forward.
Resolving the base once under the lock for both review checks fixed it.
The focused test and ./verify full passed, including 98 tooling tests.
Fresh CI and reviews are pending.

CI and both independent reviews passed on fe78806. CodeRabbit identified
a clone-wide wait during active CI. A new race test timed out first on
./ci check and then on an unrelated integration with a queued CI rerun.
Checks now take a nonblocking shared receipt lock and report pending.
Runs take the receipt lock before sharing the clone lock for revocation.
The race passed and both runs completed.

Full verification exposed a stalled shutdown test receiving a connection
reset while waiting for connection refusal. A reset alone cannot prove
shutdown. Reused the adjacent bounded port rebind check to verify both
listeners release their ports. Four focused repeats passed. ./verify full
passed including 99 tooling tests. Fresh CI and reviews remain pending.

Integrated 9620aebd6ef3a2390ed80ea07306047ac8f7e966 into
feature/development-workflow from 11bb320. Full verification and
independent CI passed with 99 tooling tests. Independent Standards and
Spec reviews and the live CodeRabbit gate reported zero findings.
The destination review passed after the fast-forward. All four criteria
are verified.
