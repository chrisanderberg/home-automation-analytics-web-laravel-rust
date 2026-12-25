# 02: Download complete control evidence as CSV

**What to build:** Let an operator download one complete control from Evidence for offline analysis, including archived controls.

Blocked by: None (can start immediately)

Status: claimed

Branch: t3/control-csv-export

Base: 9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041

[Analytics and reporting](../spec.md)

User stories: 20, 37, 38, 39, 40, 41, 42, 44

- [ ] Emit the specification’s exact 16 columns in order. Include every combination once, each entity’s own archive flag and four zero totals for missing evidence. Return a header alone if no combinations exist.
- [ ] Read one consistent snapshot at download time regardless of filters. Sort by model, condition and variant names with identifier tie-breakers. Exclude other controls, descriptions, registry data, operational metadata and derived results.
- [ ] Use UTF-8 without BOM, standard CSV quoting, lowercase booleans and exact decimal integers. Preserve names verbatim and warn beside the download about importing text columns as text to avoid spreadsheet formula interpretation.
- [ ] Use the specified evidence filename with control UUID and UTC timestamp. Retain no server copy or household labels in filenames.
- [ ] Verify HTTP output and a browser download with filters, archives, Unicode, quotes, commas, formula-like prefixes, maximum totals and concurrent submissions or resets. Confirm each download represents a coherent state.
