# Analytics and reporting

Plan single-variant rankings, two-variant comparisons and control CSV export
together, with one integrated operator acceptance walkthrough.

## Round 1 — Statistical foundations (accepted)

1. Rank by stationary acceptability alone, highest first. Use the rates and
   formula in the glossary.
2. Flag one-direction estimates of 0% or 100%. No transitions means no rank.
3. Require positive holding time in each state. Identify missing durations
   and distinguish absent evidence from insufficient evidence.
4. No additional thresholds. Show observation time and counts so limited
   evidence is apparent. Defer confidence intervals and configurable cutoffs.
5. Compare exact ratios, use competition ranks, display percentages to two
   decimal places and offer more precision on inspection.
6. Inspect results on demand for both durations, both transition counts,
   failure and recovery rates, observed and stationary acceptability,
   rank and eligible population size, limitations and exclusion reasons.

## Round 2 — Report selection and presentation (accepted)

7. Use Experiment, Evidence, Rankings and Compare views for each control.
   Offer control CSV export from Evidence, Rankings and Compare.
8. Open Rankings on the alphabetically first active variant. Provide a variant
   dropdown. Explain when none are active and allow explicit archived selection.
9. Recalculate ranks over selected models and conditions. Offer multi-select,
   Select all, Clear and Restore defaults, and indicate custom populations.
10. Exclude archived definitions by default, allow individual selection and
    label them throughout. Archived controls retain reports and exports with
    prominent archive status.
11. Default to a model-row, condition-column matrix with selectable cells,
    sticky headings, horizontal scrolling and accessible rank emphasis.
    Also offer a sortable list suitable for mobile.
12. Generate on opening, selection changes or manual refresh. Show generation
    time and keep displayed results stable between those actions.

## Round 3 — Comparing evaluation variants (accepted)

13. Select distinct Baseline and Alternative variants with dropdowns and Swap.
    Default to the first two active variants alphabetically. Allow explicit
    archived selections and explain when fewer than two variants exist.
    From Rankings, carry over the baseline and model and condition selections.
14. Default to a sortable table with each pair's scores and shared ranks,
    percentage-point change, rank movement and both calculation details.
15. Calculate score change and rank movement independently as defined in the
    glossary. Show climbs, falls and unchanged ranks.
16. Summarize selected, compared and excluded counts. Provide a visible,
    expandable exclusions section with available scores and reasons per side,
    without comparison ranks or movement.
17. Summarize counts climbing, falling and unchanged, largest climbs and falls,
    and changes to the set of leaders. Make no statistical superiority claims.
18. Offer a slope chart of the same shared ranks with explicit ties and an
    accessible table equivalent. Omit excluded pairs from the chart.

## Round 4 — CSV export (accepted)

19. Use these 16 columns in order, excluding descriptions, derived values
    and contribution identifiers.

    `control_id,control_name,control_archived,model_id,model_name,model_archived,condition_id,condition_name,condition_archived,variant_id,variant_name,variant_archived,acceptable_ms,unacceptable_ms,to_acceptable,to_unacceptable`

20. Use UTF-8 without BOM, standard comma-separated CSV quoting, one header,
    lowercase true/false and exact decimal integers. Order by model, condition
    and variant names with identifiers as deterministic tie-breakers.
21. Preserve names exactly. Warn beside the download to import text columns
    as text in spreadsheets because names may be interpreted as formulas.
22. Generate on demand from one consistent snapshot at download time,
    independent of the displayed report. Retain no server-side export copies.
23. Share export logic between browser downloads and the documented OpenAPI
    endpoint GET /api/v1/controls/{control_id}/evidence.csv protected by the
    existing installation-wide bearer token.
24. Use evidence-<control-uuid>-<UTC timestamp>.csv with timestamps formatted
    like 20261225T183000Z. Omit household labels from filenames.

## Round 5 — Edge cases, usability and acceptance (accepted)

25. Identify missing definitions and link to Experiment. Show a matrix with
    empty cells labeled No evidence, explain insufficient evidence per pair,
    and show exclusions even when no pairs qualify for comparison. Prompt
    for selection when custom filters are empty. Export just the header when
    there are no combinations.
26. Keep open results stable until refresh. Reconcile by permanent identifier,
    preserve valid selections and explain removals and new archives. Never
    substitute a replacement with the same name.
27. Encode explicit selections by identifier and view preferences in URL
    query parameters for bookmarks and browser navigation. Reopen with current
    evidence. Store no reports, snapshots or preferences on the server.
28. Calculate reports in Rust and present the results in the browser. Defer
    external JSON analytics endpoints until a consumer needs them.
29. Retire the standalone hardcoded comparison. Reproduce the Sunset and
    Fixed time reversal using synthetic evidence and real reports. Update
    trial commands, documentation and verification together.
30. Run one combined operator walkthrough with
    `./trial start analytics --scenario analytics`. Seed all examples.
    Inspect rankings and calculation details, switch variants to reverse the
    leader, filter and rerank, include archived definitions and inspect
    exclusions. Compare shared ranks, swap variants and check the slope chart.
    Download the full CSV while filtered, submit evidence, refresh and verify
    the update, then reset the trial and confirm the original results return.
    Automate checks for math, precision, concurrency, API authentication, CSV
    correctness, privacy, responsive layouts and persistence.

## Operator feedback — Compare after ticket 16 (accepted)

31. Supersede the default in decision 14. Open Compare on the slope chart
    unless an explicit view was chosen. Keep the sortable table available.
32. Show each shared pair twice, baseline left and alternative right. Order
    each side by its own rank. Break display ties alphabetically by model,
    then condition. Give each tied pair a row while preserving rank and color.
33. Show the rank, model, condition and score at each end. Join matching
    pairs with straight solid black lines. Put movement on the alternative
    side. Use black arrows everywhere, including the table and summary.
    Reserve the gradient for relative rank.
34. Hover or focus either end to highlight both ends and thicken the line.
    Fade unrelated lines. Allow click, tap and keyboard selection to hold
    the highlight until dismissed.
35. Keep both columns aligned on narrow screens. Wrap labels, tighten
    spacing and allow horizontal scrolling when needed. Verify in desktop
    and mobile Chromium and the existing synthetic analytics trial.
