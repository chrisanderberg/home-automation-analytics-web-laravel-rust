# 09: Evidence-aware lifecycle protection

**What to build:** Show which controls and definitions have evidence and guide operators through safe metadata corrections.

Blocked by: 03, 04

Status: claimed

Base: feature/experiment-definitions 2a79cc87bb7f32147d17917021533232dc549d3e

Branch: t3/protect-experiment-evidence

User stories: 19, 20, 21, 22, 23, 24, 29

- [ ] Use minimal persistent aggregate totals per combination. Any positive duration or transition count in either direction protects the affected model, condition, evaluation variant and control, including archived combinations.
- [ ] Show why protected entries cannot be deleted and offer archiving where applicable. Allow corrections with a warning that changes in meaning require a new definition. Preserve evidence across edits and archive transitions.
- [ ] Absent or entirely zero totals permit revision and remove protection. Unrelated entries remain unaffected. Do not add submission, reset or public fixture endpoints.
- [ ] Verify every aggregate field, cleared totals, scope and archival through HTTP with private synthetic fixtures. Exercise protection and correction warnings on desktop and mobile.
