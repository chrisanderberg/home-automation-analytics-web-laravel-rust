# 13: Discovery acceptance walkthrough

**What to build:** Run a command against a live synthetic trial to see how discovery follows an operator rename.

Blocked by: 07, 12

Status: claimed

Base: feature/experiment-definitions 48519f03d1d38da235b24ccbfb90b3032e9c7085

Branch: t3/experiment-discovery-walkthrough

User stories: 16, 30, 31, 33, 35, 37, 38

- [ ] Authenticate privately, list controls and discover a complete experiment. Guide the operator through a browser rename and show that the new name resolves to the original identifier.
- [ ] Show readable results and actionable failures without exposing tokens, private headers or raw request logs. Use only the intended trial and keep the API read-only.
- [ ] Verify the command against an isolated running trial before and after a rename, including failure handling and credential privacy. Document the steps and expected output.
