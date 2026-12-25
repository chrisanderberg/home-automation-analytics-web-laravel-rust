# 07: Reset evidence safely

**What to build:** Let an operator review and clear one combination from the Evidence page without disturbing other evidence.

Blocked by: 02 Inspect accumulated evidence

Status: in-progress

Branch: t3/evidence-reset-freshness
Base: feature/evidence-ingestion 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be

User stories: 25, 26, 27, 28, 29, 30

- [ ] Show the control, all three definitions, archive states and all four exact totals before explicit confirmation. Support cancellation and warn that delayed contributions can arrive after reset. Explain coordinating senders for a clean boundary.
- [ ] Enforce ownership, confirmation, reviewed totals and per-combination freshness atomically. Reject stale review, show changed totals and require fresh confirmation. Explain an already cleared row without changing it.
- [ ] Allow archived resets. Remove only the cleared row, retain archive states and any current filters, and release deletion protection only where no associated evidence remains.
- [ ] Use synthetic fixtures and independent operator sessions to test direct HTTP requests, concurrent resets, exact large values, cancellation, successful reset and remaining protection in desktop and mobile Chromium. Keep resets exclusive to browser management.
