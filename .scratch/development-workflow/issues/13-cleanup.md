# 13: Safe worktree retirement

**What to build:** Release disk space after successful integration while preserving unfinished work.

Blocked by: 02, 12

Status: resolved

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

Standards found no issues on 0197dc1. Spec found that a checkout from a
different repository under ignored build output was missing from the
clone's worktree list. A two-repository regression reproduced its removal
with uncommitted work, and a second red test covered a nested bare clone.
Both pass with a filesystem walk that also recognizes .git files and
directories, avoids symlink traversal and propagates scan errors so
cleanup skips. The eligible case still passes with a link to the operator
repository under target.

Independent CI passed on 0197dc1. Corrected ./verify full passed with
109 tooling tests. Fresh committed CI and reviews remain pending.

Independent CI and Standards passed on e182e06. Spec identified that a
commit reachable only through refs/worktree/save could be lost. Red
tests reproduced this and a unique ORIG_HEAD. Retirement now preserves
worktrees with private worktree, bisect or rewritten refs and additional
private reflogs, and includes ORIG_HEAD in the reachability check. Both
regressions and eligible cleanup passed.

Corrected ./verify full passed with 111 tooling tests. Fresh committed
CI and reviews remain pending.

Independent CI passed on 6326d86. Both reviews reproduced a private
SAVE_HEAD outside the previous checks. The new regression failed before
limiting worktree administrative entries to expected files, an empty refs
directory and the HEAD reflog. Unknown entries, symlinks and FETCH_HEAD
preserve the checkout. A separate red test exposed a custom ref named
COMMIT_EDITMSG, so check its reachability alongside ORIG_HEAD when Git
recognizes a revision. All three focused examples passed.

Corrected ./verify full passed with 114 tooling tests. Fresh committed
CI and reviews remain pending.

Independent CI passed on ae7c207. Both reviews identified a detached
commit retained only by the old ID in the private HEAD log after deleting
a reflog entry. The reproducer failed with formatted Git output. The
corrected check validates raw entries, checks both nonzero IDs, skips a
truncated log and requires reachability from the verified candidate itself.
This conservatively preserves worktrees whose history also includes
commits saved only on another branch. Focused regressions passed.

Corrected ./verify full passed with 116 tooling tests. Fresh committed
CI and reviews remain pending.

Independent CI and Spec passed on 6a97248. Standards flagged repeated
private-ref examples. Extracted the common assertion while retaining each
named test and its expected reason. ./verify full passed with 116 tooling
tests. Fresh committed CI and reviews remain pending.

Standards and Spec passed on 4ee8504. Independent CI passed. CodeRabbit
identified two unnecessary skips. A stopped synthetic trial protected
its checkout but the retained lock still prevented cleanup after the real
trial retire command. The failing test now passes. Accept only empty,
regular, correctly named locks held exclusively by the cleanup command
and an empty trial directory. An active lock or retained trial still
prevents retirement.

The second red test repeated real migrations and touched an unchanged
synthetic database. This replaces the earlier metadata-only check for
the registered development database. Store only a digest in addition to
device and inode in the local marker. Preserve changed content and
replacement databases, including byte-identical replacements. Inode
alone would lose in-place edits. Keep the previous timestamp checks
for local configuration. No raw data goes into evidence.

Corrected ./verify full passed with 122 tooling tests. Nine focused
trial, development and database checks also passed after consolidating
fixture setup. Fresh independent CI and reviews remain pending.

Independent CI, Standards and Spec passed on 38ee756. CodeRabbit found
two retirement races. A synthetic in-flight write completed between the
identity check and development lock. A separate real CI run waited on the
integration lock for a different target while losing its source checkout.
Both regressions failed before the fixes and passed after them.

Setup, dev, trial, verify and CI now retain shared directory locks for
their lifetime. The standalone scripts also run in isolation in disposable
fixtures. Retirement acquires exclusive access without waiting under the
clone lock, so a queued run on this checkout prevents cleanup without
blocking unrelated worktrees. Recheck the complete registration identity
after process locks and clean checks immediately before removal.

./verify full passed with 124 tooling tests. Fresh independent CI,
including Docker because setup and verify changed, and reviews remain pending.

Independent full and Docker CI passed on 88dad2a. CodeRabbit reported
that verification and build children can outlive their launchers. Red
tests terminated only the verify, setup and dev parents. Their synthetic
Cargo children remained alive but an exclusive checkout lock succeeded.
The launchers now pass the directory descriptor to child commands so
their shared lock survives parent termination. Setup includes installation,
key generation, migrations and smoke serving. Dev and trial include build
and runtime children. Trial preserves its separate trial lock. Five focused
tests passed, including npm installation and a killed trial launcher.

./verify full passed with 129 tooling tests. Fresh independent full and
Docker CI and reviews remain pending.

Final candidate 69d88fcf8981c62283baece8fed113398ff580b3 passed
./verify full with 129 tooling tests and independent full and Docker CI.
Standards and Spec passed. CodeRabbit run and check reported zero findings.
./integrate fast-forwarded feature/development-workflow from f91545e,
rechecked the shared review evidence in the destination and retired the
registered haa-workflow-13 checkout. The workflow/13 branch remains at
the reviewed commit.
