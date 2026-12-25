# Evidence ingestion and management interview

## Round 1 — Scope and architecture (accepted)

1. Deliver ingestion, inspection and reset together. Defer export and reports.
2. Senders classify observations and aggregate measurements outside the application. Keep raw observations out.
3. Accept one contribution per request.
4. Share the discovery credential. Only operators can reset evidence through the browser.
5. Commit increments and identifier synchronously in one SQLite transaction before acknowledgment.
6. Keep the unlinked identifier registry permanently. Measure growth and document its cost. See [the acceptance decision](../../docs/adr/0004-evidence-acceptance.md).

## Round 2 — Submission and retries (accepted)

7. Publish POST /api/v1/evidence in OpenAPI, following Rust discovery versioning.
8. Require one JSON object containing exactly control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable and to_unacceptable once each. Use permanent identifiers and explicit zeros.
9. Each increment is a JSON integer from 0 through 9223372036854775807. Allow independent increments with at least one positive value. Reject the entire contribution on overflow. Document precision for JavaScript clients.
10. Require a fresh random UUIDv4 in Idempotency-Key per contribution. Ignore UUID letter case. Retry with the same key.
11. Return 204 after commit. After authentication and key validation, check duplicates before inspecting body or combination. Return 409 duplicate_contribution even after reset or deletion. This confirms only prior key acceptance.
12. Wait up to five seconds for SQLite write access. Return 503 temporarily_unavailable with Retry-After on persistent contention. Retry temporary or uncertain outcomes with the original key. Distinguish configuration and validation errors for correction.

## Round 3 — Inspection and management (accepted)

13. Link a dedicated Evidence page from each control detail page, including archived controls. Keep configuration separate.
14. Show only combinations with a positive total. Distinguish no evidence from no filter matches. Reserve the complete grid for reports.
15. Allow combined model, condition and evaluation variant filters, including clearly marked archived entries. Preserve filters through refresh and reset and offer a clear action.
16. Show readable durations with exact milliseconds accessible and whole transition counts. Preserve full integer precision. Use a responsive desktop table and readable mobile layout.
17. Refresh manually, preserve filters and show the last successful refresh time. Avoid polling.
18. Confirm a single combination by control and all three definitions with all four exact totals. Atomically reject stale totals and require fresh confirmation. Explain an already cleared row. Allow archived resets, preserve archive states and accepted identifiers, and release deletion protection only where no evidence remains. Warn about delayed contributions and coordinating senders for a clean observation boundary. Defer bulk resets.

## Round 4 — Failures, privacy and recovery (accepted)

19. Use stable JSON error codes distinguishing malformed input or key (400), unauthorized (401), duplicate (409), unsupported media type (415), invalid measurements, references, inactivity or overflow (422), internal failure (500), and disabled or temporarily unavailable API (503). Return 204 on success.
20. Keep individual submissions and rejections out of logs. Omit credentials, identifiers, measurements, payloads and household metadata. Return actionable errors to senders and allow sanitized infrastructure diagnostics.
21. Limit request bodies to 4 KiB and return 413 for oversized requests. Defer application rate limits.
22. Use existing manual backup and restore commands. Restore totals and registry from one consistent snapshot. Pause senders during recovery and coordinate resumption. Document loss of later acknowledged data and duplicate protection beyond the restored history. Defer replication and separate registry storage.
23. Keep totals until explicit reset and identifiers indefinitely through deletion. Measure synthetic storage growth and document capacity guidance.
24. Verify concurrent identical and distinct keys, uncertain retries, lifecycle and reset races, overflow and precision, container replacement, backup and recovery of totals and identifiers, token rotation, and privacy in logs and diagnostics using synthetic data.

## Round 5 — Integration, operator trials and acceptance (accepted)

25. Publish an integration guide with executable synthetic curl examples covering authentication, discovery, submission, retries, errors and credential rotation alongside OpenAPI. Defer client libraries.
26. Extend the trial command with a guided sender that discovers identifiers and submits synthetic evidence through the authenticated API without exposing credentials. Demonstrate accumulation, duplicate rejection and retries after reset.
27. Walk the operator through inspecting existing evidence, contributing, refreshing, filtering, retrying, archiving and observing rejection, resetting, checking deletion eligibility, retrying after reset and verifying persistence across restart.
28. Track freshness per combination. Any intervening evidence change invalidates reset confirmation, even if a reset and new submissions reproduce the same four totals.
29. Read Go source and documentation to identify equivalent features and edge cases for Rust. No comparison runs, parity tests or parity report. Assess the Rust implementation against its approved specification and operator acceptance criteria.
30. Complete the feature when Rust verification, independent reviews, the project review gate and operator acceptance pass.
