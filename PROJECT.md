# Home automation analytics

An operator wants to know which strategy works best for a control, and how
that answer changes when they measure success differently. For example,
compare sunset and fixed-time lighting across weekdays and weekends, then
check whether allowing a wider timing window changes their ranks.

External control systems classify proposed states as acceptable or
unacceptable. Collect aggregate holding durations and user-initiated
transition counts. Preserve privacy throughout ingestion, storage, logging
and export. Keep raw events, personal observations and request logs out of
the project. Use synthetic examples for development.

The web app will manage experiment definitions, collect evidence and export
a control's CSV for independent offline analysis. Make both reports easy to
find from the same control.

- Show a model-by-condition grid with global ranks for one evaluation variant.
- Compare two variants using only combinations rankable in both. Show rank
  movement and explain exclusions so operators can test hypotheses.

Prioritize simple Docker deployment on a home network with persistent local
storage. A single executable is convenient during development and optional
for distribution.
