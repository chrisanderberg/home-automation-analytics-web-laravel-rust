# 13: Rehearse the complete operator journey

**What to build:** Guide the operator through a complete synthetic evidence lifecycle using the isolated trial command and real authenticated sender requests.

Blocked by: 04 Enforce experiment lifecycle during ingestion, 06 Filter and refresh evidence, 08 Protect resets against concurrent ingestion

Status: claimed

Branch: t3/implement-evidence-ingestion-issue-13
Base: feature/evidence-ingestion a044b15ed01d350f8cc43ca574f081cea2265d7d

User stories: 18, 19, 21, 22, 24, 25, 26, 28, 29, 30, 35

- [ ] Discover identifiers and contribute through the authenticated API without exposing credentials or requiring handwritten JSON. Keep retry keys available privately for guided steps.
- [ ] Walk through inspecting existing totals, submitting, refreshing, filtering and retrying. Verify accumulation, duplicate rejection and preservation of filters through refresh and reset.
- [ ] Archive a definition, observe rejection of a fresh contribution, reset archived evidence and check deletion eligibility. Retry an accepted key and show that cleared totals stay clear.
- [ ] Restart the trial and verify retained state and duplicate protection. Distinguish a combination reset from resetting the entire trial. Extend launcher and browser checks for isolation and privacy, and document the operator acceptance walkthrough.
