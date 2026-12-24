# 02: Quota-aware review scheduling

**What to build:** Schedule ready candidates around included CLI capacity while continuing unrelated work.

Blocked by: None

Status: resolved

- [x] Consult machine-readable usage before submission. Fail closed on missing, ambiguous, unavailable or exhausted capacity. Keep approvals and paid-credit restrictions intact.
- [x] Provide a coordinator queue that prioritizes blockers and reserves capacity for an impending feature review without blocking its prerequisites.
- [x] Document waiting, resumption and concurrent coordination. Exercise scheduling with synthetic CLI responses and no billable tests.

## Comments

Claimed on efficiency/02 from feature/workflow-efficiency at 755e22c7945969387d8d8e2596e5d4126a3ac885. Confirmed scheduler CLI seam with synthetic usage responses.

Implemented an explicit coordinator queue on schedule and run. A shared
submission lock prevents concurrent local submissions. Run checks fresh
included capacity and revalidates the candidate before sending anything
for review. Scheduling creates no approval and stores no usage response.

Red tests exposed submission at zero and ambiguous capacity, missing queue
and retry guidance, and overlapping reviews. Green after changes with 57
tests in test_review and test_integration using disposable repositories and
a synthetic CLI. Reran both together after fixture and parser updates caused
mixed versions during the first run. Setup, agent registration and diff
checks passed. Confirmed the installed usage event shape and advisory path
without submitting a live review. Full verification, reviews, CI and
integration pending coordinator sequencing.

Merged feature/workflow-efficiency at f496ccb while retaining the original
review base. The advisory command selected this branch using the installed
CLI. Full verification passed, including all 145 tooling tests. No usage
response or timing data was added to version control.

Standards reported zero findings. Spec flagged capacity from another
repository. A failing synthetic test showed the mismatch permitted a
submission. Usage now must match the checkout's GitHub origin. The test
passes for rejection and later resumption with a matching SSH origin.
Full verification passed again. Fresh reviews and CI pending.

Integrated 8104e083118d3e19030acc0f0930a04ea3e759ec into
feature/workflow-efficiency by fast-forward. Independent CI and full
verification passed. Docker checks were inapplicable. Standards, Spec and
CodeRabbit each reported zero findings. The post-integration review check
passed and the registered source worktree was retired.

After assembled review at `93908b2`, the concurrent submission test
requires the specific lock rejection. A null repository must produce the
unknown-capacity diagnostic. Disposable changes to both guards failed the
focused tests. The scheduler itself is unchanged.

At `f19f16d`, CodeRabbit identified a gap in revocation coverage. Every
uncertain usage case now starts with verified approval and checks rejection,
no submission and lost approval independently. A disposable change retaining
approval on unknown status or state failed both corresponding cases.

At `7b309c8`, Standards, Spec, full, Docker and isolated CI passed.
CodeRabbit flagged a partial usage report with available included reviews
and an unavailable credit lookup. A synthetic CLI test first received a
generic diagnostic. Included capacity is now validated independently.
A partial report still blocks submission and reports incomplete usage.
Advisory scheduling preserves the receipt. Starting a new attempt revokes
it before the usage check. Focused usage tests, full verification and all
Docker suites passed. Fresh reviews and isolated CI pending.
