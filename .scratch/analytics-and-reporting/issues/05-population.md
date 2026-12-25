# 05: Customize the report population

**What to build:** Let an operator focus Rankings on a question or include historical definitions without reactivation.

Blocked by: 01

Status: resolved

Branch: t3/population-analytics

Base: feature/analytics-and-reporting at f07769e7263587dfd1bca618123db4fe866f9d68

[Analytics and reporting](../spec.md)

User stories: 4, 16, 17, 18, 19, 20

- [x] Offer model and condition multi-select with Select all, Clear and Restore defaults. Recompute the full selected cross product and global ranks. Identify custom populations and eligible counts.
- [x] Identify archived exclusions, allow archived models, conditions and variants to be explicitly selected and label them throughout. Preserve reporting on prominently labeled archived controls.
- [x] Prompt on explicit empty selections. Link missing definitions to Experiment, explain absent active options and retain a matrix when all evidence is absent.
- [x] Verify population changes through HTTP and desktop and mobile Chromium, including a weekend-only rerank, archived-only options and restoration of active defaults.

## Implementation and verification

- Rankings uses comma-separated permanent identifiers for explicit model and condition choices. Clear sends `none` so an empty selection stays empty. Select all includes archives. Restore defaults removes the explicit choices and returns to the first active variant and all active models and conditions.
- HTTP/Inertia first returned All for a Weekend-only request and omitted explicitly selected archives. All six focused Rankings tests passed after filtering the control's definitions before matrix construction and ranking. The previous active-only variant expectation now allows an explicitly chosen archive.
- Chromium first failed at missing definitions. Both desktop keyboard and mobile touch journeys passed, including the Experiment link, Weekend moving from rank 2 to 1, Clear, Select all, archived-only model and variant options, archived control reporting and restoring defaults.
- Parallel setup, full verification and diff checks passed. Full verification covered Rust formatting, Clippy, 94 Rust tests, TypeScript, frontend checks and build, both Chromium sizes and 187 tooling tests. The feature branch was already merged at the recorded base.

## Standards follow-up

- Extracted one typed browser helper for evidence submission, bearer authentication, a fresh idempotency key per request and the HTTP 204 assertion. Reset, population and comparison journeys retain their synthetic measurements inline.
- `./verify full` passed with 96 Rust tests, frontend checks and build, desktop and mobile Chromium, and 187 tooling tests. `git diff --check` passed.

## Feature branch update

- Merged `52b22df` while retaining the original ticket base. Rankings and Compare use the shared ResultCell type, variant and totals queries, and browser evidence submission helper.
- Ticket 08 resolves the unused comparison details warning. Desktop and mobile Chromium inspected both sides of ranked and excluded pairs, including an available score without a shared rank.
- `./verify full` passed in 264418 ms with 97 Rust tests, formatting, Clippy, TypeScript, frontend checks and build, both Chromium sizes and 187 tooling tests. The staged diff check passed.

## Integration

Independent CI passed full and Docker checks for
`8e3215452785d8ac07bf036ae0328b732073e3c6`. Standards, Spec and CodeRabbit
each reported zero findings after the shared query, helper ordering and
browser submission changes and integration of ticket 08. The review receipt
passed before and after the fast-forward to feature/analytics-and-reporting.
