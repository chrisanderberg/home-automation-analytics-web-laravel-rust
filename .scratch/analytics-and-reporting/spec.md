# Analytics and reporting

Status: ready-for-agent

## Problem Statement

I can collect evidence for my controls, but I still have to work out which strategy ranks highest and whether changing my definition of success changes the answer. The lighting demonstration uses fixed scores. It cannot tell me how my own models perform on weekdays or weekends, show how much evidence supports a result, or explain why a pair disappears from a comparison. I also need a complete, reproducible input for independent analysis.

## Solution

Give each control a Rankings view for one evaluation variant, a Compare view for two variants and a complete evidence CSV. Let me inspect how a score was calculated, narrow the population and see why a pair cannot be ranked. Compare the same eligible pairs on both sides so a change in membership cannot masquerade as rank movement. Let me revisit the analysis with current evidence or download the totals for offline work.

## User Stories

1. As an operator, I want Experiment, Evidence, Rankings and Compare together, so that I can move from setup to interpretation within one control.
2. As an operator, I want an initial report with active definitions, so that I can start without configuring filters.
3. As an operator, I want to change the evaluation variant, so that I can examine a different standard of success.
4. As an operator, I want missing definitions identified with a link to Experiment, so that I know how to complete setup.
5. As an operator, I want models down the rows and conditions across the columns, so that I can compare strategies in context.
6. As an operator, I want each cell to show stationary acceptability and global rank, so that I can see both performance and position.
7. As an operator, I want a sortable list on my phone, so that I can find a result without navigating a wide grid.
8. As an operator, I want to inspect holding durations and transition counts, so that I can judge how much evidence supports a score.
9. As an operator, I want to inspect failure and recovery rates, so that I can understand the estimate.
10. As an operator, I want observed and stationary acceptability labeled separately, so that I can distinguish elapsed time from a long-run estimate.
11. As an operator, I want one-direction estimates flagged, so that I can recognize the limitations of a 0% or 100% result.
12. As an operator, I want to distinguish absent evidence from incomplete evidence, so that I know whether any measurements have arrived.
13. As an operator, I want precise exclusion reasons, so that I know which durations or transitions are missing.
14. As an operator, I want exact ties to share a rank, so that display order cannot decide a winner.
15. As an operator, I want extra precision on demand, so that I can investigate different ranks with identical displayed percentages.
16. As an operator, I want to select multiple models and conditions, so that I can rerank only the pairs relevant to my question.
17. As an operator, I want to clear, select all or restore defaults, so that I can quickly change the population.
18. As an operator, I want to see when a population is custom and how many pairs qualify, so that I can interpret its ranks.
19. As an operator, I want archived exclusions identified and selectable, so that I can include historical evidence deliberately.
20. As an operator, I want reports and exports for archived controls, so that I can investigate retired experiments without reactivation.
21. As an operator, I want a generation time and manual refresh, so that I can inspect stable results while evidence arrives.
22. As an operator, I want bookmarks and browser navigation to restore my choices, so that I can repeat an analysis with current evidence.
23. As an operator, I want changes to selected definitions explained, so that name reuse cannot silently change my question.
24. As an operator, I want Rankings to carry my selection into Compare, so that I can test a hypothesis without rebuilding the report.
25. As an operator, I want distinct baseline and alternative variants, so that each comparison has a clear direction.
26. As an operator, I want guidance when too few variants exist, so that I can add one or explicitly include an archived option.
27. As an operator, I want both sides ranked over the same eligible pairs, so that missing evidence cannot create artificial movement.
28. As an operator, I want scores and ranks side by side, so that I can see whether an improving model fell behind its peers.
29. As an operator, I want percentage-point changes and rank movements, so that I can distinguish the size of a gain from its effect on position.
30. As an operator, I want to swap variants, so that I can reverse the question without losing my population.
31. As an operator, I want to inspect calculations on either side, so that I can investigate a surprising reversal.
32. As an operator, I want selected, compared and excluded counts, so that I know how much of the population supports the comparison.
33. As an operator, I want excluded pairs and their available scores visible even when none qualify, so that I can diagnose gaps.
34. As an operator, I want a summary of climbs, falls, unchanged ranks and the largest movements, so that I can find meaningful changes quickly.
35. As an operator, I want changes to tied leaders identified, so that I can see whether the top group changed.
36. As an operator, I want to follow a named pair between two independently ordered lists and check the table, so that I can see who overtook whom and verify exact values.
37. As an operator, I want to download a complete control CSV from any evidence or report view, so that filters cannot accidentally narrow my offline dataset.
38. As an analyst, I want identifiers, names and archive status alongside exact evidence totals, so that I can join exports across renames.
39. As an analyst, I want zero rows for combinations without evidence and a header even for empty controls, so that I can distinguish missing measurements from missing definitions.
40. As an analyst, I want stable column and row ordering, so that I can reuse import scripts and compare downloads.
41. As an operator, I want a warning about spreadsheet interpretation, so that I can import names safely without losing their original text.
42. As an analyst, I want a consistent snapshot at download time, so that concurrent changes cannot mix incompatible totals in a file.
43. As an external API client, I want an authenticated and documented CSV download, so that I can automate the same analysis available through the browser.
44. As an operator, I want filenames without household labels and no retained server copies, so that downloading evidence leaves fewer sensitive artifacts.
45. As an operator, I want a resettable synthetic trial powered by real evidence, so that I can verify the entire workflow before using it at home.

## Implementation Decisions

### Calculation and ranking (decisions 1–6)

- Calculate in Rust from the existing four aggregate totals for each control, model, condition and evaluation variant. Use the same calculation for both reports. Keep overlapping conditions separate. Never sum them to infer overall observation time.
- Failure rate is transitions to unacceptable divided by acceptable holding time. Recovery rate is transitions to acceptable divided by unacceptable holding time. Use the same time unit for both and label it. Stationary acceptability is recovery rate divided by the sum of both rates. Observed acceptability is acceptable time divided by total holding time when positive. Only stationary acceptability determines rank.
- All four totals zero means No evidence. Otherwise mark Insufficient evidence if either holding duration is zero or both transition counts are zero. Explain each applicable reason. Keep unrankable pairs visible without a numeric rank. Leave undefined measures unavailable.
- With both durations positive, one transition in either direction suffices. Flag zero failures as a one-direction 100% estimate and zero recoveries as a one-direction 0% estimate. Apply no other sample threshold.
- Compare exact ratios throughout the supported range of totals, including intermediate products that exceed the input integer range. Global rank is one plus the count of eligible pairs with a strictly higher score across the entire selected population for that variant. Exact ties yield competition ranks such as 1, 2, 2, 4. Presentation sorting and rounding never break ties or change eligibility.
- Color readable rank numbers in the matrix and list, both shared-rank columns and slope endpoints. Use a compact legend from green (0) through yellow (0.5) to red (1). Sample at `(rank - 1 + tieSize / 2) / eligibleCount` using the actual competition rank and all pairs sharing it, including the pair itself. Ranks 1, 1, 3, 3 sample at 0.25, 0.25, 0.75, 0.75. Ranks 1, 1, 1, 4 sample at 0.375, 0.375, 0.375, 0.875. A single pair or all tied pairs get yellow. Leave unrankable pairs neutral and out of the calculation. Recompute on filtering, independently per Compare side. Sorting preserves colors.
- Show percentages to two decimal places with more precision on inspection. Provide both durations, counts, rates, observed and stationary acceptability, rank with eligible population size, limitations and exclusion reasons as applicable. Inspection uses the same evidence as the displayed result.

### Control reports (decisions 7–12 and 25–28)

- Keep Experiment, Evidence, Rankings and Compare consistently accessible within a control. Offer the full control export from the latter three. Clearly label archived controls and keep their reports and downloads available.
- Default to all active models and conditions. Start Rankings with the alphabetically first active variant. Offer a dropdown. Explain absent active options and allow explicit archived selection. Identify archived exclusions and label archived selections throughout. Archival alone never disqualifies an explicitly selected pair.
- Form every pair of selected models and conditions, including combinations without evidence. Recompute ranks on selection changes. Provide multi-select, Select all, Clear and Restore defaults. Distinguish a custom population from defaults. An explicit empty selection prompts for choices. Missing definitions link back to Experiment.
- Default to a matrix with model rows, condition columns, sticky headings, horizontal scrolling and selectable results. Emphasize higher ranks using accessible text and visual cues. Offer an equivalent sortable list suitable for small screens. Keep the matrix visible when evidence is absent.
- Generate each report from one consistent read on opening, selection changes or manual refresh. Display its generation time. Keep values stable while inspecting, sorting or switching presentation. Avoid polling and background recalculation.
- Represent explicit choices by permanent identifiers and view preferences in URL query parameters. Preserve browser navigation and bookmarks while loading current evidence on reopening. Keep names, evidence and credentials out of URLs. Store no report history or preferences on the server.
- Reconcile within the control and definition type on refresh. Defaults follow active membership. Preserve valid explicit choices, identify new archives and explain removed choices. Never resolve missing identifiers by name, broaden an emptied custom population to defaults or pull in another control’s data.

### Variant comparison (decisions 13–18, updated by 31–35)

- Offer distinct Baseline and Alternative dropdowns and Swap. Start with the first two active variants alphabetically. From Rankings carry over the selected models, conditions and baseline and offer a distinct active alternative when available. Explain shortages and allow explicit archived choices. Never silently fill a missing slot with an archived variant.
- Intersect rankable pairs across both variants before ranking either side. Recalculate competition ranks separately within this shared population. A global rank from Rankings can differ from the corresponding shared-population rank.
- Default to the slope chart when no view is specified. Honor explicit table and chart choices in bookmarks and history. Keep an accessible sortable table of model, condition, both scores and shared ranks, acceptability change and rank movement. Offer details for both sides. Compute percentage-point change from unrounded alternative minus baseline probabilities multiplied by 100. Subtract alternative rank from baseline rank. Positive movement means a climb, negative a fall and zero unchanged. Swap reverses the sides and signed changes.
- Show selected, compared and excluded counts. A visible expandable section lists each excluded pair once, with available scores and reasons for each unrankable side. Give these pairs no shared ranks or movement. If none qualify, show the exclusions without inventing leaders or movements.
- Use black movement arrows throughout Compare, including summary counts and largest changes. Show absolute places in the table and at the alternative end of each chart line (↑ 2, ↓ 2, → 0). Keep accessible direction and count text. Summary counts measure pairs. Reserve the gradient for relative rank. Keep names and scores neutral.
- Summarize counts climbing, falling and unchanged, largest climbs and falls including ties, and whether the set of rank-one pairs changed. Describe results without claiming statistical superiority.
- Show two ranked columns, baseline left and alternative right. Display each shared pair once on each side with its model, condition, score and colored rank. Exclude unrankable pairs. Order each column independently by ascending shared rank regardless of table sort. Give tied pairs separate rows in alphabetical model then condition order. Mark ties and preserve their competition rank and midpoint color. Calculate movement from ranks even when physical rows differ.
- Draw one straight solid black line between the matching endpoints of each pair. Match by model and condition identifiers. Keep lines attached to the correct rows through Swap, filtering, refresh, resizing and label wrapping. On mobile retain both columns with compact spacing, wrapped labels and horizontal scrolling when needed.
- Hovering or focusing either endpoint highlights both endpoints, thickens their line and fades unrelated lines. Allow selection from either end by click, tap or keyboard. Keep the highlight after pointer or focus leaves until dismissed or another pair is selected. Provide keyboard and touch dismissal.

### Control export (decisions 19–24)

- Use one export implementation for the operator download and GET /api/v1/controls/{control_id}/evidence.csv. Document the operation, CSV response, authentication and errors in OpenAPI. Apply the existing installation bearer token and API error conventions to external requests. Keep the token out of browser code.
- Generate from a single consistent snapshot taken at download time, even if the open report is older. Include exactly one row per model, condition and variant combination of the control, covering all archive states regardless of selections. Fill missing evidence with four zeros. Return only the header when no combinations exist. Retain no server-side file.
- Emit exactly these columns in order.

| Positions | Columns in order |
| --- | --- |
| 1–3 | control_id, control_name, control_archived |
| 4–6 | model_id, model_name, model_archived |
| 7–9 | condition_id, condition_name, condition_archived |
| 10–12 | variant_id, variant_name, variant_archived |
| 13–16 | acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable |

- Use UTF-8 without a byte order mark, one header, standard comma-separated quoting, lowercase true and false and exact decimal integers. Order by model, condition and variant names with permanent identifiers as deterministic tie-breakers. Preserve each entity’s own archive status.
- Preserve display names exactly, including formula-like prefixes. Warn beside downloads that spreadsheets may interpret names as formulas and advise importing text columns as text. Exclude descriptions, contribution identifiers, operational metadata, statistics and ranks.
- Use the attachment filename pattern `evidence-<control-uuid>-<UTC timestamp>.csv`, with a timestamp such as `20261225T183000Z`. Keep household labels out of filenames.

## Testing Decisions

Use synthetic inputs only. Begin each behavior with a failing test at the highest applicable approved boundary. Assert visible outcomes, downloaded bytes and subsequent public reads. Avoid coupling tests to internal helpers, query plans or storage layout.

1. **Rust HTTP, Inertia and OpenAPI.** Extend existing control, discovery contract, evidence and concurrent SQLite journeys. Use independently worked examples for rates and ranks. With 900 ms acceptable, 100 ms unacceptable, three failures and one recovery, expect 90% observed and 75% stationary acceptability. Cover zeros, partial inputs, one-direction flags, large totals, near ties that display identically, exact ties and population changes. Verify both reports against committed evidence, including a baseline leader excluded on the alternative side, swaps, no common pairs, stale identifiers and independent concurrent writers. Check coherent reads during submissions and resets. Compare browser and API exports at unchanged state, parse all 16 columns, and check escaping, Unicode, formula-like names, exact integers, archive flags, zero rows, header-only files, ordering, filename, control isolation and authentication failures against the documented contract.
2. **Desktop and mobile Chromium.** Extend control and evidence journeys. Exercise keyboard and touch navigation, matrix scrolling, sortable lists and tables, result inspection, separate rows for tied pairs and equivalent accessible values. Verify archive inclusion, empty states, comparison summaries, carry-over, Swap, bookmark reopening, back and forward, stale choices, stable inspection before refresh, spreadsheet guidance and full downloads under filters.
3. **Trial and Docker.** Extend the existing synthetic launcher, isolation, restart, reset and container persistence checks. Replace fixed demonstration assertions with the evidence-driven reversal. Verify fresh installation isolation, persistence of results from retained totals, repeatable trial reset and privacy of diagnostics using synthetic markers. Keep secrets, request payloads, evidence and household labels out of logs and review artifacts.

### Compare correction (decisions 31–35)

Use the two approved boundaries below. Existing Rust and Docker checks continue unchanged.

- **Desktop and mobile Chromium.** Check the default and explicit views, both ordered sets of named endpoints, scores, independent rank colors and the actual lines between matching pairs. Include crossings and tied ranks where row order differs from movement. Check solid black lines and black movement arrows throughout Compare, accessible labels, focus, hover, pinned selection and dismissal. Exercise long labels, narrow screens, table sorting, Swap and restored bookmarks.
- **Synthetic analytics trial.** Exercise the Evening lighting reversal with filters and archived choices. Trace a pair in both directions, swap variants and reconcile scores, ranks and movements with the table. Update the operator walkthrough in the same change.

## Out of Scope

Confidence intervals, statistical significance claims, configurable evidence thresholds, combined scores, time-series analysis, saved reports, historical snapshots, live updates, external JSON analytics endpoints, filtered CSVs and derived statistics in exports. No changes to contribution acceptance, raw event collection, device control, account management, production deployment or Go compatibility testing.

## Further Notes

### One operator acceptance walkthrough (decisions 29–30)

Retire the standalone hardcoded comparison and its navigation. Update the trial launcher, documentation and verification together. Keep synthetic data isolated from normal installations. Use one verified revision for the entire walkthrough.

1. Start `./trial start analytics --scenario analytics`. Seed synthetic Evening lighting evidence so Sunset leads at ±5 minutes and Fixed time leads at ±30 minutes through the real calculations.
2. Inspect a score and its supporting evidence. Switch variants, narrow the population, verify reranking and include an archived definition. Inspect missing and insufficient evidence.
3. Carry the selection into Compare. Trace Fixed time / All from third on the left to first on the right with Weekday and All selected and archived Timer included. Confirm ↑ 2, inspect exclusions, swap variants and verify ↓ 2 and agreement with the table.
4. Download while filtered and confirm the CSV still includes the full control, archived definitions and combinations without evidence.
5. Submit additional synthetic evidence. Verify the open report stays stable until refresh, then observe the updated result. Stop, reset and restart the trial to recover the original ranking.

Follow the established local integration and review workflow. Present all three capabilities for one operator acceptance after clean feature verification and review. Obtain separate approval for a main merge and for deployment.
