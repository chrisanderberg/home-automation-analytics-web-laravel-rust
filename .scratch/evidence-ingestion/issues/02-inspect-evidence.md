# 02: Inspect accumulated evidence

**What to build:** Give operators a dedicated Evidence page for each control, including archived controls, so they can inspect what has accumulated.

Blocked by: None (can start immediately)

Status: ready-for-agent

User stories: 18, 19, 20, 22, 23

- [ ] Link from control details and identify the control, model, condition and evaluation variant with their individual archive states. Keep other controls’ data separate.
- [ ] Show only combinations with at least one positive total, including duration-only and transition-only evidence. Show a clear empty state even when the control is ready.
- [ ] Display both durations in days, hours, minutes, seconds and milliseconds, omitting zero units and showing zero as 0s. Make exact milliseconds accessible and show both whole transition counts without rounding through the signed 64-bit maximum.
- [ ] Use existing private synthetic fixtures for HTTP and desktop/mobile Chromium journeys. Verify responsive navigation, readable totals and reload without requiring a sender or a public fixture endpoint.
