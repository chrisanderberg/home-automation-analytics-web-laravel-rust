# 11: Safely delete controls

**What to build:** Review the full impact of control deletion and confirm by typing the control name.

Blocked by: 09

Status: claimed

Base: feature/experiment-definitions b3c3fddb63e58e1d021f91b2c0f746358b4bb875

Branch: t3/delete-control

User stories: 16, 23, 24, 25, 26, 29

- [ ] Show counts for each definition type including archived entries and explain permanent identifier retirement. Allow cancellation. Disable protected deletion and explain why.
- [ ] Require the typed name and current confirmation on the server. Refresh impact and require reconfirmation after a rename or change of owned definitions, including replacements with identical counts.
- [ ] Check current evidence and confirmation atomically with deleting the control and all owned definitions. Reject stale, partial and direct bypass attempts without changes. Preserve unrelated entries and retire every removed identifier.
- [ ] Exercise intervening changes, late evidence, cleared totals and name reuse with HTTP requests and private fixtures. Check cancel, incorrect input, refreshed impact and successful deletion on desktop and mobile.
