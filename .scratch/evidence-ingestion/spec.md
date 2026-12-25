# Evidence ingestion and management

Status: ready-for-agent

## Problem Statement

I can define an experiment and discover its identifiers, but my automation systems cannot yet submit measurements. I need to know that a lost response will never cause a retry to count twice. I also need to see what has accumulated and clear mistaken evidence without losing another combination’s totals or erasing evidence that arrived while I was reviewing the reset.

## Solution

A sender submits one aggregate contribution for a discovered combination and keeps its pending copy until acceptance is confirmed. The application commits the increments and remembers the contribution identifier. From each control, the operator can inspect and filter current totals, refresh them on demand and confirm a reset of exactly the evidence reviewed. A guided synthetic trial demonstrates the entire workflow.

## User Stories

1. As an operator, I want to manage controls without configuring a sender, so that I can prepare experiments offline.
2. As an operator, I want one installation credential for discovery and ingestion, so that I can connect and rotate senders consistently.
3. As an integration author, I want versioned documentation and executable examples, so that I can build a sender without reading application code.
4. As a sender, I want to use discovered permanent identifiers, so that a rename or reused name cannot redirect my pending evidence.
5. As a sender, I want to report aggregate increments, so that I can keep raw observations private and avoid tracking lifetime totals.
6. As a sender, I want to submit one combination at a time, so that I can retry each contribution independently.
7. As a sender, I want to report transitions and durations independently, so that I can submit whichever measurements are available.
8. As a sender, I want to contribute explicitly to overlapping conditions, so that each applicable context receives its full measurements.
9. As a sender, I want precise validation errors, so that I can correct a rejected submission without guessing what was recorded.
10. As a sender, I want inactive and invalid combinations distinguished, so that I can identify suspension or incorrect configuration.
11. As a sender, I want acknowledgment after durable acceptance, so that I can discard my pending copy safely.
12. As a sender, I want to retry an uncertain submission with its original key, so that a lost response cannot double the totals.
13. As a sender, I want duplicate recognition after deletion or reset, so that I can retire old retries without restoring cleared evidence.
14. As a sender, I want a failed first attempt to leave my key available, so that I can correct the failure and resubmit.
15. As a sender, I want a retry signal during contention, so that I can back off without abandoning evidence.
16. As an operator, I want concurrent distinct submissions to accumulate exactly once each, so that simultaneous senders cannot overwrite one another.
17. As an operator, I want overflow to reject the entire contribution, so that all four totals remain consistent.
18. As an operator, I want evidence accessible from each control, so that I can check whether a ready experiment is receiving data.
19. As an operator, I want archived items identified alongside current ones, so that I can inspect historical evidence.
20. As an operator, I want to see only combinations with evidence, so that unused combinations do not obscure activity.
21. As an operator, I want to combine and clear filters, so that I can isolate a particular model, condition or evaluation variant.
22. As an operator, I want distinct empty and filtered states, so that I know when clearing filters might reveal evidence.
23. As an operator, I want readable durations and exact values on desktop and mobile, so that I can verify even very large totals.
24. As an operator, I want manual refresh and a visible refresh time, so that I can check freshness without losing my place.
25. As an operator, I want to review or cancel a single reset, so that I can protect unrelated evidence.
26. As an operator, I want intervening changes to invalidate confirmation even at identical totals, so that I cannot clear replacement evidence accidentally.
27. As an operator, I want to know when another operator already cleared a combination, so that I understand why my reset had no effect.
28. As an operator, I want to reset archived evidence without reactivating anything, so that I can correct historical data safely.
29. As an operator, I want deletion protection to follow remaining evidence, so that shared definitions stay protected until all associated totals are clear.
30. As an operator, I want guidance about delayed submissions, so that I can coordinate a clean observation boundary.
31. As an operator, I want submissions and rejections kept out of logs, so that troubleshooting cannot disclose household activity.
32. As an operator, I want totals and duplicate protection to survive replacement and credential rotation, so that maintenance preserves accepted evidence.
33. As an operator, I want consistent recovery instructions, so that I understand which acknowledgments an older backup can preserve.
34. As an operator, I want measured guidance on registry growth, so that I can plan storage for my reporting frequency.
35. As an operator, I want a guided synthetic sender, so that I can rehearse the workflow without handling credentials or connecting devices.

## Implementation Decisions

### Submission and discovery

- Extend the existing versioned OpenAPI contract with POST /api/v1/evidence. Share discovery’s installation-wide ANALYTICS_API_TOKEN bearer credential and configuration checks. With a missing or short token (under 32 characters), start normally and disable both protected APIs. Keep browser management independent of the token. Rotation preserves all data.
- Senders classify observations externally. For each applicable combination, including All and overlapping conditions, send the full applicable increments independently. Infer no additional combinations. Operators coordinate overlapping sources. Readiness describes configuration alone.
- Authenticate, validate a single Idempotency-Key header and check the permanent registry before inspecting the contribution body or combination. Require a fresh random UUIDv4 per contribution, case-insensitive, unchanged across retries. Duplicate recognition is installation-wide and takes precedence even when the body or references have changed.
- Accept one application/json object up to 4 KiB (4,096 bytes). Require each field below exactly once. Reject extra or repeated fields, omissions, nulls, coercion, numeric strings, booleans and decimal or exponent forms of increments.

| Field | Meaning |
| --- | --- |
| control_id | Discovered control UUID string |
| model_id | Model UUID string |
| condition_id | Condition UUID string |
| variant_id | Evaluation variant UUID string |
| acceptable_ms | Whole milliseconds held acceptable |
| unacceptable_ms | Whole milliseconds held unacceptable |
| to_acceptable | User-initiated transitions from unacceptable to acceptable |
| to_unacceptable | User-initiated transitions from acceptable to unacceptable |

- Each increment is an integer from zero through 9,223,372,036,854,775,807. Require at least one positive increment. Explicit zeros allow arbitrary partial contributions. Impose no ratios or ordering between measurements.
- Validate identity, type, ownership and active status at acceptance. Never follow a retired identifier to a replacement. Reactivating the same combination permits accumulation alongside retained totals.

### Acceptance and retries

- Extend persistent SQLite combination totals with per-combination freshness and a permanent registry containing only accepted identifiers. Preserve existing totals. Never link registry entries to definitions, payloads, senders, timestamps or totals.
- Make duplicate detection, eligibility checks, addition of all four increments, freshness change and key registration one synchronous atomic operation. Treat absent totals as zero. Serialize competing writes with lifecycle and reset operations. Distinct accepted contributions accumulate. Concurrent reuse adds at most once.
- Reject overflow of any signed 64-bit total and roll back the whole operation. A failed first attempt leaves its key available. Keep totals until explicit reset and keys indefinitely through archive, reset, deletion and name reuse. Discard individual payloads.
- Respond with empty 204 only after commit. Return a JSON object with a single stable error code in the error field on failure. Publish the codes and examples in OpenAPI. Distinguish each cause listed within a status.

| Status | Meaning |
| --- | --- |
| 400 | Missing key, invalid key or malformed JSON |
| 401 | Missing or invalid credential |
| 409 | duplicate_contribution confirms prior acceptance of the key alone |
| 413 | Body exceeds 4 KiB |
| 415 | Unsupported media type |
| 422 | Invalid payload, invalid combination, inactive combination or aggregate overflow |
| 500 | Unexpected internal failure |
| 503 | API unconfigured or temporarily_unavailable due to contention |

- Wait up to five seconds for SQLite write access. On timeout include Retry-After with temporarily_unavailable. Retry temporary failures, lost responses and uncertain outcomes with the original key. Correct configuration and validation errors before resubmission. A sender retrying its own contribution can discard it on 204 or duplicate confirmation. Never claim that the original payload matched.

### Inspection and reset

- Link a dedicated Evidence page from every control detail page, including archived controls. Show only combinations with a positive total. Identify the control, model, condition, evaluation variant and each archive state. Distinguish no evidence from no filter matches.
- Combine independent filters for all three definition types, including archived entries. Offer clear filters. Preserve selections across refreshes and resets, even when the last matching row disappears. Show the last successful refresh time and refresh manually without polling.
- Use a responsive desktop table and readable mobile layout. Show durations in days, hours, minutes, seconds and milliseconds, omit zero units and show zero as 0s. Make exact milliseconds accessible. Preserve every digit of durations and whole transition counts through transport, display and confirmation, including above JavaScript’s safe integer range.
- Offer reset only in browser management. Present one combination with the control and three definition names, archive states and four exact totals. Allow cancellation. Warn that a previously unseen delayed contribution can count after reset if still eligible. Coordinate pending submissions with senders for a clean boundary.
- Require explicit confirmation. Atomically check ownership, reviewed values and freshness before clearing. Any evidence change for this combination invalidates confirmation, including a reset followed by new evidence reproducing identical totals. Freshness must survive row removal and recreation without reusing the reviewed state. Unrelated submissions do not invalidate confirmation.
- On conflict clear nothing, present current values and require fresh review. Explain an already cleared combination without changing it. On success clear only the selected totals and remove the empty row. Preserve every archive state and accepted identifier. Release deletion protection only for entries with no remaining associated evidence, including archived combinations.

### Privacy, recovery and integration

- Keep request logs, raw events, household observations and individual rejection history out of the application. Allow sanitized infrastructure diagnostics only. Exclude secrets, identifiers, measurements, household metadata and payloads from logs and reviews. Never echo submitted values or internal diagnostics in errors.
- Use existing manual backups. Restore totals, freshness and registry together from one consistent snapshot. Document pausing senders during recovery and coordinating resumption. A restored snapshot loses later acknowledgments and keys. Discarded contributions may be unrecoverable, and retries of keys absent from the snapshot can be accepted.
- Measure synthetic database growth with increasing numbers of unique accepted keys for a fixed combination. Document workload, observed storage cost and capacity estimates by reporting frequency.
- Publish executable synthetic curl examples for secure authentication, discovery, submission, errors, retries and rotation alongside OpenAPI. Explain lossless integer handling for JavaScript clients. Keep credentials out of command history and output.
- Extend the isolated trial command with a guided sender using real authenticated discovery and submission. Manage trial credentials privately and retain the necessary synthetic retry key across guided steps. Distinguish clearing one combination from resetting the entire trial.

## Testing Decisions

Start with failing tests at the highest applicable public boundary. Assert responses, subsequent reads and operator-visible outcomes with synthetic data. Avoid assertions about private helpers, table layouts or framework internals.

1. **Rust HTTP and OpenAPI.** Extend existing discovery contract, control lifecycle and shared SQLite concurrency tests. Check documented requests and responses against actual HTTP exchanges. Cover authentication and duplicate precedence, malformed and repeated fields, 4,096 and 4,097 byte bodies, partial and all-zero inputs, precision, overflow, wrong ownership and types, archive, reactivation, deletion and name reuse. Exercise competing identical and distinct keys, uncertain responses, failed retries, contention, lifecycle changes and resets. Verify unchanged state on rejection, stale confirmation at identical totals, unrelated combinations, protected deletion and retries after reset. Use independent clients and disposable migrated databases.
2. **Desktop and mobile Chromium.** Extend existing control journeys. Verify navigation, empty states, archive labels, exact large values, combined filters, manual refresh, cancellation, conflicts between operators, already cleared evidence and successful resets. Check persistence after reload and deletion eligibility with shared definitions.
3. **Trial and Docker verification.** Extend existing launcher, deployment and recovery checks. Exercise guided submission, isolation, persistence, privacy of success and failure diagnostics, credential rotation, container replacement and manual snapshot recovery. Verify both restored totals and duplicate behavior before and after the snapshot boundary. Measure synthetic storage growth and publish guidance.

## Out of Scope

CSV export, analytical reports and rankings, device control, observation classification, raw event ingestion, batch submission, asynchronous processing, automatic inference of combinations, individual contribution history or reversal, bulk or external resets, per-sender credentials or attribution, client libraries, application rate limiting, scheduled backups, replication and separate registry storage.

## Further Notes

Use Go as a planning reference only. No Go execution, comparison tests or parity report are required.

For operator acceptance, inspect existing synthetic evidence, submit and refresh, verify accumulation and duplicate handling, combine filters, archive a definition and observe rejection of a fresh contribution. Reset archived evidence, check deletion eligibility, retry an accepted key and verify the totals stay clear. Restart the trial and verify persistence.

Follow the approved development workflow through clean Rust verification including Docker, independent Standards and Spec reviews and the project CodeRabbit gate. Present the verified revision for operator acceptance. Obtain separate authorization for a main merge and for deployment.
