# Experiment definition management and discovery

Status: ready-for-agent

## Problem Statement

I can try a synthetic lighting comparison, but I cannot define my own controls or tell an external system which strategies, contexts and evaluation standards belong together. I need an experiment to keep its identity when I correct a name and to protect historical meaning when I retire or replace a strategy.

## Solution

Open the installation's shared controls on the home page. Guide me from an empty installation through creating a control, adding its first model and checking which combinations are ready. Let me manage definitions on a dedicated page, suspend an experiment safely and discover permanent identifiers from an external system. Keep the illustrative comparison separate from my collection.

## User Stories

1. As an operator, I want to open my controls directly, so that I can resume work without knowing a special address.
2. As a first-time operator, I want a clear first action and a separate synthetic example, so that I can learn without seeding my installation.
3. As an operator, I want to name a control and optionally describe it, so that I can evaluate a behavior spanning several devices.
4. As an operator, I want All and Default created with each new control and no preselected model, so that I can start with my own strategy.
5. As an operator, I want a summary of each control's status and definition counts, so that I can choose which experiment to work on.
6. As an operator, I want a dedicated page with all three definition types, so that I can manage one experiment together.
7. As an operator, I want separate models for Sunset and Sunset minus 15 minutes, so that different strategy settings retain distinct identities.
8. As an operator, I want overlapping conditions such as Weekday and Rainy, so that an external system can evaluate both contexts independently.
9. As an operator, I want multiple evaluation variants, so that I can compare strategies under different standards.
10. As an operator, I want to rename, archive or remove All and Default like other definitions, so that removed defaults stay removed.
11. As an operator, I want to save incomplete controls and see every missing active definition type, so that I can configure experiments in stages.
12. As an operator, I want all valid combinations available automatically, so that I never enroll individual combinations.
13. As an operator, I want readiness distinguished from incoming evidence, so that I understand what the application can verify.
14. As an operator, I want clear validation with my draft retained, so that I can correct blank, duplicate or oversized values.
15. As an operator, I want names scoped by control and definition type, so that I can reuse familiar labels without ambiguity.
16. As an operator, I want edits to preserve identifiers and release former names, so that I can reuse a name without transferring history.
17. As an operator, I want to copy permanent identifiers, so that I can check external configuration.
18. As an operator, I want to compare a stale draft with current values, so that another browser's edits cannot be silently overwritten.
19. As an operator, I want to archive individual definitions and find them again, so that I can resume unchanged strategies, contexts or standards.
20. As an operator, I want to suspend a whole experiment and still manage its definitions, so that I can prepare a revised configuration.
21. As an operator, I want reactivation to preserve each child's current archive status, so that retired definitions remain retired.
22. As an operator, I want to correct metadata with guidance on changes in meaning, so that I can preserve historical interpretation.
23. As an operator, I want deletion blocked while any affected evidence remains, so that hidden archived combinations are protected too.
24. As an operator, I want to revise or delete entries without evidence, including after a future reset, so that unused definitions can be replaced.
25. As an operator, I want to see the full impact of deletion and cancel or confirm it, so that I understand which identifiers will retire.
26. As an operator, I want fresh confirmation when the deletion target changes, so that I cannot unknowingly delete newly added definitions.
27. As an operator, I want guidance on safe metadata, so that I avoid recording observations or credentials.
28. As an operator, I want the same collection across browsers and container replacements, so that my work persists.
29. As an operator, I want complete desktop and mobile workflows, so that I can manage experiments from either device.
30. As an integrator, I want to list controls with their identifiers and archive states, so that I can offer a control picker.
31. As an integrator, I want to look up a control by name, so that I can retain its permanent identifier.
32. As an integrator, I want to resolve a definition by control identifier, type and name, so that a similarly named entry cannot be selected by mistake.
33. As an integrator, I want to discover a whole experiment in one request, so that setup does not require a separate request per definition.
34. As an integrator, I want to distinguish missing entries, archived definitions and suspended controls, so that I can diagnose unavailable combinations.
35. As an operator, I want to configure and rotate one discovery credential independently of browser management, so that I can control external access without changing identifiers.
36. As an integrator, I want versioned, verified API documentation, so that I can rely on documented requests, responses and errors.
37. As an operator, I want independent empty and populated trials, so that I can repeat setup and lifecycle checks safely.
38. As an operator, I want a readable discovery exercise across a browser rename, so that I can verify continuity without exposing credentials.

## Implementation Decisions

### Installation and management

- Start with empty persistent SQLite storage on a fresh Rust installation. Everyone with browser access shares one collection and has full management authority. Document the trusted home network assumption and the limits of API authentication. Keep browser management usable without a discovery token.
- Open controls at the application root. Offer “Create your first control” on an empty installation and link to the clearly labelled, separate synthetic comparison. Keep the existing demonstration usable without creating experiment records.
- Show name, status and counts by definition type on each control summary. Give each control its own management page. Default to active entries with visible archived counts and a Show archived option for controls and each definition type. Keep archived entries reachable even if every entry is archived. Provide a discreet Copy ID action for each control and definition.
- Adapt compatible Go React components and browser journeys to the Rust application's Inertia conventions. Support keyboard and touch interaction, readable errors and usable dialogs across desktop and mobile.

### Identity, configuration and lifecycle

- A control owns one ongoing experiment. Create it atomically with the All condition, Default evaluation variant and no models. Treat both initial definitions as ordinary entries. Never recreate removed defaults. External systems run strategies, determine applicable conditions and evaluate acceptability. Store only definition metadata, identity and lifecycle information needed for management.
- Require nonblank names of at most 100 characters after trimming and collapsing Unicode whitespace runs to single spaces. Preserve display capitalization. Use identical Unicode case folding and spacing rules for uniqueness and discovery. Allow optional descriptions up to 2,000 characters. Explain safe metadata entry. Keep raw events, personal observations, credentials, submitted metadata, payloads and request logs out of operational diagnostics.
- Control names are unique installation-wide. Definition names are unique within their control and type. Enforce uniqueness across active and archived entries, including concurrent writes. Allow an entry to retain its own matched name. Renaming immediately frees the old name. Edits and archive transitions preserve identifiers. Deletion permanently retires identifiers even when names are reused.
- An active control is Ready when it has at least one active model, condition and evaluation variant. Every combination of these is valid without registration. Otherwise it is Incomplete. Archived takes precedence over either status and suspends every combination. Show missing active types independently of suspension. Readiness makes no claim about incoming data.
- Archive and reactivate immediately without a confirmation dialog. Preserve evidence and each child's independent status. Allow management, including adding definitions, while a control is archived. Reactivation resumes the same meaning with the current child configuration.
- Reject stale edits without partial writes. Retain the draft, show current values and require review before resubmission. Preserve input on validation failures.

### Evidence and deletion safeguards

- Use minimal persistent aggregate storage per combination. Any positive holding duration or transition count in either direction protects all affected entries, including the parent control and archived entries. Missing or entirely zero totals leave entries unprotected. Allow metadata corrections while evidence remains and warn that changing meaning requires a new definition. The operator judges meaning and coordinates changes with external systems.
- Disable protected deletion, explain why and offer archiving where applicable. Allow revision or deletion when no evidence remains. Confirm individual deletion with a permanent identifier retirement warning. For controls, show the number of owned entries of each type including archived entries, explain permanent retirement and require the operator to type the control name. Cancellation leaves everything intact.
- Enforce confirmation, ownership, freshness and current evidence restrictions on the server atomically with deletion, including direct requests. A renamed individual target, changed control name or changed collection of owned definitions requires updated impact and fresh confirmation. Detect replacement even when counts match. Delete an eligible control and its children together or leave everything unchanged.

### Discovery contract

- Provide read-only discovery under the first major API version, v1. Introduce a new major version for breaking changes. Keep the existing framework version endpoint separate. Maintain OpenAPI documentation for operations, authentication, requests, responses and errors. The Rust contract may differ from Go. Document deliberate differences and keep names out of URLs.
- Protect all discovery operations with one installation-wide bearer token supplied through ANALYTICS_API_TOKEN. Supply no default. With a missing token or one shorter than 32 characters, start normally and return 503 for discovery. Otherwise reject missing, invalid or ambiguous credentials with 401 and a bearer challenge before lookup. Document secure generation and rotation by changing the environment and restarting. Rotation invalidates the old token and preserves data and identifiers. Keep credentials out of browser management, URLs, logs, application storage and version control.
- List all controls including archived ones with only identifier, display name and archive status. Support individual control lookup by name and definition lookup by control identifier, type and name. Return identity, display name and archive state. Distinguish parent suspension from individual archival. Resolve reused names to the current holder. Report missing or mismatched references without trying another scope.
- Discover a whole experiment by control name in one request. Include the control and all three groups of definitions with their identifiers, names and individual archive states, including archived entries and empty groups. Keep archived results distinguishable from missing results. Do not expose evidence or provide API writes.

### Operator trials

- Extend the isolated trial launcher with independent empty and populated scenarios. Retain each across restarts and reset only the selected trial to its initial state. Include ready, incomplete and archived controls plus editable and evidence-protected entries in the populated scenario. Keep fixtures out of production.
- Supply a walkthrough with expected results and reset instructions. Provide a command against the running trial that authenticates, lists controls, discovers an experiment and shows identifier continuity before and after an operator rename in the browser. Keep credentials private.

## Testing Decisions

- Follow test-first development at the highest practical public boundary. Extend the existing Rust HTTP tests for Inertia and JSON. Assert returned behavior and subsequent reads from independent sessions against disposable migrated SQLite. Avoid assertions about internal storage layout. Compare difficult synthetic scenarios against pinned Go behavior while keeping Rust verification independently runnable.
- Exercise defaults, incomplete and suspended states, overlapping conditions, name and description boundaries, Unicode matching, concurrent uniqueness, scope isolation, stale edits, archival and reactivation. Verify rename, reuse, deletion and replacement never redirect an existing identifier. Exercise concurrent changes using clients sharing the same disposable database.
- Seed private synthetic aggregate fixtures for absent, zero, duration-only and transition-only totals. Cover each affected definition type, archived combinations, parent controls and unrelated controls. Simulate cleared totals. Attempt deletion directly, after intervening changes and after evidence appears. Verify rejected changes leave state intact. No public fixture writer.
- Exercise all discovery operations through HTTP, including unavailable configuration, authentication failures, malformed requests, unknown and mismatched references, archived parents and children, empty experiments and name reuse. Check actual success and error responses, request constraints and authentication against OpenAPI in CI. Fail on contract drift.
- Extend desktop and mobile Chromium journeys through empty setup, navigation, defaults, validation recovery, edit conflicts, copying identifiers, archive visibility, restoration, protected deletion and cancellation and confirmation of eligible deletion. Check results after reload. Retain the separate synthetic comparison journey.
- Exercise the trial launcher and discovery command for isolation, persistence, reset and credential privacy. Extend Docker replacement checks on a retained volume for names, identifiers, archive states, evidence protection and token rotation. Keep startup and privacy checks. Use only synthetic inputs and keep sensitive diagnostics out of reviews.
- Follow the approved development workflow for assignment routing and local metrics, up to three parallel implementers in isolated worktrees, serialized integration, independent clean CI, Standards and Spec reviews and scheduled CodeRabbit gates. Repeat verification and reviews on the assembled feature, including Docker. Freeze the verified revision for operator acceptance. Obtain separate authorization before merging to main.

## Out of Scope

Evidence submission, aggregation, duplicate detection, contribution registration, operator evidence resets, evidence reporting, ranking, variant comparisons, CSV export, automation execution, device control, executable evaluation rules, browser authentication, per-user permissions, multiple tokens, API writes to definitions, Go data migration and production deployment.

## Further Notes

The Go reference at 4ed72a8 supplies 29 original user stories. The Rust interview expands those outcomes with a controls-first home page, dedicated management pages, stronger safety checks, authenticated versioned discovery including listing and whole-experiment lookup, verified OpenAPI documentation and two trial scenarios. No existing integration depends on the Go wire format. A fresh installation requires discovering its own identifiers.

The feature branch starts from main at 3e4229347274ab069f5290adc7682c9be53c0690.
