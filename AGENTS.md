# Home Automation Analytics

Read [PROJECT.md](PROJECT.md) for the operator's goals and [GLOSSARY.md](GLOSSARY.md)
for the agreed language. Both describe the intended product. Check the current
Rust code, tests and feature spec before claiming a behavior is implemented.
This Rust project is authoritative. Keep design decisions here. Other projects
are experiments described in the [historical port guide](docs/port.md).

Use synthetic examples only. Keep raw events, household observations and
request logs out of the application. Exclude credentials, databases, request
payloads and household data from reviews. Keep review output local.

## Project workflow

- For acceptance corrections too, use `grill-with-docs`, `to-spec` and `to-tickets` before dispatching `implement-spec`.
- For dispatch, escalation, handoffs, recording metrics and GitHub CLI access,
  follow the [assignment guide](docs/agents/assignments.md).
- Use Matt Pocock's `grill-with-docs` to clarify behavior and `domain-modeling`
  to keep one glossary. Follow the [domain guide](docs/agents/domain.md).
- Use `to-spec` and `to-tickets` for agreed work. Follow the
  [local Markdown tracker](docs/agents/issue-tracker.md) and
  [triage labels](docs/agents/triage-labels.md). Create Rust specs and
  tickets under `.scratch/<feature>/` as work is agreed.
- Use `implement-spec` and `tdd` for implementation. Start each behavior
  with a failing test at its public boundary, then make it pass and refactor.
- Follow the [workflow specification](.scratch/development-workflow/spec.md)
  and [integration decision](docs/adr/0001-development-workflow.md). Claim
  unblocked tickets in separate worktrees. Coordinate up to three concurrent
  implementers. Record verification and review outcomes in the tracker.
- During bootstrap, run the [existing checks](README.md#verification) and
  enforce each additional check as it becomes available. Report missing
  capabilities explicitly. Use `code-review` for independent Standards and
  Spec reviews, then the project CodeRabbit gate once installed.
- Keep work local through acceptance. Obtain operator approval for scope,
  user-facing acceptance and every main merge. Push authorized main merges
  and monitor Actions. Deployment requires separate authorization.
- Follow the [deployment decision](docs/adr/0002-deployment.md) for production.

## Laravel for Rust application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
