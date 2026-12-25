# 09: Summarize ranking changes

**What to build:** Let an operator see which pairs moved most and whether the leading group changed.

Blocked by: 07

Status: claimed

Branch: `t3/movement-summary` from `feature/analytics-and-reporting` at `749500d8d976d9fed27085ed73e566ba74cfd93e`.

[Analytics and reporting](../spec.md)

User stories: 34, 35

- [ ] Count climbs, falls and unchanged shared ranks. Identify every pair tied for largest climb or fall and handle absent directions explicitly.
- [ ] Compare the full sets of rank-one pairs by identity. Omit statistical superiority claims, excluded pairs and fictitious leaders when none qualify.
- [ ] Verify through HTTP and Chromium with tied leaders, a changed tie membership, unchanged ranks, Swap and an empty intersection.
