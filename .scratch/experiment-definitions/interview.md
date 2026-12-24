# Experiment definitions interview

## Round 1 — Accepted scope

1. Preserve the 29 operator and integrator stories and business rules from
   [Go at 4ed72a8](https://github.com/chrisanderberg/home-automation-analytics-web-laravel-go/blob/4ed72a8e8d933c2caa0fb44223b79bee6a7539d3/.scratch/experiment-definitions/spec.md).
   Record intentional differences here. The new entry point below supersedes
   the original navigation in story 1.
2. Include both discovery endpoints with the final Go installation-wide
   bearer token behavior from the first release. Reuse it for ingestion later.
3. Protect controls and definitions against deletion while affected evidence
   remains, including archived combinations. Use minimal persistent aggregate
   storage and synthetic fixtures. Defer submission, aggregation and resets
   to evidence ingestion.
4. Reuse compatible Go React components and browser journeys. Improve navigation,
   accessibility, mobile usability and consistency where helpful.
5. Keep browser management shared and unauthenticated on a trusted home
   network. Document that anyone with browser access can make changes and
   that the discovery credential does not protect the management interface.
6. Open controls at the application root. Keep the synthetic lighting example
   available on a separate, clearly labelled page until real reports replace it.

## Round 2 — Accepted management experience

7. Give each control its own management page. On the home page, summarize
   its name, status, definition counts and readiness to collect evidence.
8. Show active entries by default, with a visible archived count and a
   Show archived option for controls and each definition type. Archived
   entries continue to reserve their names.
9. Allow editing archived controls and managing their definitions, including
   adding new ones. Reactivation preserves each child's current archive state.
10. Disable deletion when evidence exists, explain why and offer archiving
    where applicable. Recheck evidence on the server when applying deletion.
11. Confirm individual deletion in a dialog explaining permanent identifier
    retirement. For control deletion show counts by definition type including
    archived entries and require typing the control name. Archive and
    reactivate immediately without a dialog.
12. Provide a discreet Copy ID action for each control and definition.

## Round 3 — Accepted validation and safety rules

13. Limit names to 100 characters and optional descriptions to 2,000.
    Preserve whitespace normalization, display capitalization and Unicode
    case-insensitive name matching.
14. Require fresh confirmation if the control name or its collection of
    definitions changes while deletion is pending. Show updated impact.
    A renamed individual definition also requires fresh confirmation.
15. Reject stale edits without losing the draft. Show the latest values
    for review before the operator can save again.
16. Show Ready or Incomplete for active controls and Archived for suspended
    controls. Always identify missing active definition types. Readiness
    describes configuration alone.
17. When evidence exists, warn that edits may correct metadata but changes
    in meaning require a new definition. The operator judges meaning.
18. Exact Go API compatibility is optional. Go is incomplete and has no
    dependent clients. Keep useful conventions and document deliberate
    improvements in Rust. The discovery and authentication scope in round 1
    still applies.

## Round 4 — Accepted external integration

19. Support discovery of a whole experiment by control name in one request.
    Include the control and all its models, conditions and evaluation variants
    with identifiers, names and individual archive states. Keep individual
    lookups available.
20. Allow authenticated clients to list all controls, including archived
    controls. Return only identifiers, names and archive states.
21. Put the new public discovery API under `/api/v1/`. Use a new major
    version for future breaking changes.
22. Maintain an OpenAPI specification covering authentication, requests,
    responses and errors. Verify it against application behavior in CI.
23. Keep one installation-wide bearer token for now. Isolate authentication
    so independently revocable credentials can be considered later.
24. External integrations have read-only access to experiment definitions.
    Operators manage them in the browser. Evidence submission comes later.

## Round 5 — Accepted operator trials and verification

25. Start fresh installations empty. Offer Create your first control and
    link to the separate synthetic demonstration. Never seed production
    with trial experiments automatically.
26. Provide independent, persistent, resettable empty and populated scenarios
    through the trial launcher. Include incomplete, ready and archived
    controls and selected evidence-protected definitions in the populated trial.
27. Provide a command that exercises the running trial's authenticated API,
    lists controls, discovers an experiment and demonstrates identifier
    continuity across a browser rename. Show readable results without
    exposing credentials.
28. Require every management workflow on desktop and mobile. Exercise both
    viewport sizes in browser tests, including dialogs, validation failures,
    archive management and copying identifiers.
29. Follow the existing integration and acceptance workflow unchanged,
    including assignment routing and metrics, parallel implementation, TDD,
    independent reviews, scheduled CodeRabbit reviews, clean CI, Docker
    verification, operator acceptance and separate main merge authorization.
