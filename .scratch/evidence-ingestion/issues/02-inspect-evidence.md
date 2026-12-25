# 02: Inspect accumulated evidence

**What to build:** Give operators a dedicated Evidence page for each control, including archived controls, so they can inspect what has accumulated.

Blocked by: None (can start immediately)

Status: resolved

Branch: t3/implement-ticket-02

Base: 9dfa895c5f6f9bfdd100d0940f4e14f8f1d1edaa

User stories: 18, 19, 20, 22, 23

- [x] Link from control details and identify the control, model, condition and evaluation variant with their individual archive states. Keep other controls’ data separate.
- [x] Show only combinations with at least one positive total, including duration-only and transition-only evidence. Show a clear empty state even when the control is ready.
- [x] Display both durations in days, hours, minutes, seconds and milliseconds, omitting zero units and showing zero as 0s. Make exact milliseconds accessible and show both whole transition counts without rounding through the signed 64-bit maximum.
- [x] Use existing private synthetic fixtures for HTTP and desktop/mobile Chromium journeys. Verify responsive navigation, readable totals and reload without requiring a sender or a public fixture endpoint.

## Implementation verification

- Setup passed. Before implementation the HTTP inspection check returned 404 and Chromium failed at navigation from a ready control.
- `./verify full` passed in 249,397 ms including formatting, Clippy, 52 Rust tests, frontend checks and build, desktop and mobile Chromium, and 174 tooling tests.
- Private synthetic fixtures covered control isolation, each positive measurement independently, zero totals, archived navigation, exact large values and reload.
- Clean CI passed full verification and Docker for `5853b86bb124004f0950e835f021bee2db74816a`. Standards and Spec each reported zero findings. CodeRabbit passed. The review receipt passed before and after fast-forward to `feature/evidence-ingestion`.
