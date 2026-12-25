# 02: Download complete control evidence as CSV

**What to build:** Let an operator download one complete control from Evidence for offline analysis, including archived controls.

Blocked by: None (can start immediately)

Status: resolved

Branch: t3/control-csv-export

Base: 9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041

[Analytics and reporting](../spec.md)

User stories: 20, 37, 38, 39, 40, 41, 42, 44

- [x] Emit the specification’s exact 16 columns in order. Include every combination once, each entity’s own archive flag and four zero totals for missing evidence. Return a header alone if no combinations exist.
- [x] Read one consistent snapshot at download time regardless of filters. Sort by model, condition and variant names with identifier tie-breakers. Exclude other controls, descriptions, registry data, operational metadata and derived results.
- [x] Use UTF-8 without BOM, standard CSV quoting, lowercase booleans and exact decimal integers. Preserve names verbatim and warn beside the download about importing text columns as text to avoid spreadsheet formula interpretation.
- [x] Use the specified evidence filename with control UUID and UTC timestamp. Retain no server copy or household labels in filenames.
- [x] Verify HTTP output and a browser download with filters, archives, Unicode, quotes, commas, formula-like prefixes, maximum totals and concurrent submissions or resets. Confirm each download represents a coherent state.

## Comments

Implemented the Evidence download and reusable EvidenceDownload link in
a5134a1. One SQLite statement reads all labels, archive flags and totals.
A cursor feeds the CSV writer and the response holds the finished bytes in
memory. No server file is created. The authenticated API remains ticket 13.

The initial empty-control HTTP test failed without a download route, then
passed with the header attachment. The archived-control test found no rows
until the full combination query and CSV encoding were added. All three
focused export tests passed, including comparison against committed states
during ordered submissions from an independent SQLite client. Chromium
failed at the missing spreadsheet guidance, then passed at 1280 and 375
pixels with keyboard and touch downloads on filtered and archived views.

The feature branch was current at the claimed base. ./setup --parallel
passed. ./verify full passed in 309640 ms with formatting, Clippy, 88 Rust
tests, frontend checks and build, both Chromium journeys and 185 tooling
tests. Independent reviews, CI and integration remain with the coordinator.

Merged feature/analytics-and-reporting at 3fa8b89 into the CSV candidate.
Resolved the route conflict by keeping both Rankings and the Evidence CSV
download. ./verify full passed in 350405 ms, including Rust and frontend
checks, both Chromium journeys and 187 tooling tests.

Independent CI passed full and Docker checks for b9609294b9b8acdc685b26714aadbb65a0dec459
against 3fa8b89788a4961ee5ba9f10aa63d0fc3e558047. Standards, Spec and
CodeRabbit reported zero findings. The review receipt passed before and
after the feature fast-forward.
