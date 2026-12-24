# 02: Quota-aware review scheduling

**What to build:** Schedule ready candidates around included CLI capacity while continuing unrelated work.

Blocked by: None

Status: claimed

- [ ] Consult machine-readable usage before submission. Fail closed on missing, ambiguous, unavailable or exhausted capacity. Keep approvals and paid-credit restrictions intact.
- [ ] Provide a coordinator queue that prioritizes blockers and reserves capacity for an impending feature review without blocking its prerequisites.
- [ ] Document waiting, resumption and concurrent coordination. Exercise scheduling with synthetic CLI responses and no billable tests.

## Comments

Claimed on efficiency/02 from feature/workflow-efficiency at 755e22c7945969387d8d8e2596e5d4126a3ac885. Confirmed scheduler CLI seam with synthetic usage responses.
