# 02: Quota-aware review scheduling

**What to build:** Schedule ready candidates around included CLI capacity while continuing unrelated work.

Blocked by: None

Status: ready-for-agent

- [ ] Consult machine-readable usage before submission. Fail closed on missing, ambiguous, unavailable or exhausted capacity. Keep approvals and paid-credit restrictions intact.
- [ ] Provide a coordinator queue that prioritizes blockers and reserves capacity for an impending feature review without blocking its prerequisites.
- [ ] Document waiting, resumption and concurrent coordination. Exercise scheduling with synthetic CLI responses and no billable tests.

## Comments
