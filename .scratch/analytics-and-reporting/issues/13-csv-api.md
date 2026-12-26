# 13: Expose authenticated CSV downloads through the API

**What to build:** Let an external client retrieve the same full control CSV through the versioned evidence CSV endpoint using the existing installation token.

Blocked by: 02

Status: claimed

Branch: t3/implement-csv-api

Base: f07769e7263587dfd1bca618123db4fe866f9d68

[Analytics and reporting](../spec.md)

User stories: 38, 39, 40, 42, 43, 44

- [x] Support GET /api/v1/controls/{control_id}/evidence.csv with the shared export behavior and documented CSV attachment response. Describe authentication, schema and errors in OpenAPI.
- [x] Enforce the existing API authentication precedence and error conventions for unavailable configuration, invalid credentials and unknown controls. Keep credentials out of the browser, URLs and diagnostics.
- [x] Verify public HTTP exchanges against OpenAPI, including archive access, control isolation, a header-only download and identical CSV bytes across interfaces for unchanged data.

## Comments

Implemented in 40a5d05. The API uses the installation bearer middleware
and the operator CSV exporter. OpenAPI 1.2.0 documents the attachment,
columns, authentication and errors. Malformed and unknown control IDs
return the same JSON 404 after authentication.

The initial unavailable-configuration request returned 404 instead of 503.
The next tests caught the default 404 body, missing attachment contract
and acceptance of a UUID without hyphens. All 11 OpenAPI and three export
tests passed, including byte equality for empty and archived controls
with a second control present.

./setup --parallel passed. Merging feature/analytics-and-reporting before
and after verification reported the original base was current. ./verify
full passed in 321989 ms, including formatting, Clippy, 94 Rust tests,
frontend checks and build, Chromium and 187 tooling tests. Independent
review, CI and integration remain with the coordinator.

Merged feature/analytics-and-reporting at 4ec2e248 into b9642427 without
conflicts. The original ticket base is unchanged. Only the CSV API, its
OpenAPI contract, tests and this ticket differ from the feature branch.
./verify full passed in 297350 ms, including formatting, Clippy, 99 Rust
tests, frontend checks and build, Chromium and 187 tooling tests.

Addressed the Standards warning by sharing the expected HTTP method across
OpenAPI response checks, authentication requests and example coverage.
The request builder still substitutes the control identifier. No application
behavior or test cases changed. ./verify full passed in 268554 ms, including
99 Rust tests and 187 tooling tests.

Merged feature/analytics-and-reporting at 5fa39f64 into 4ca12b95 without
conflicts. The original base and CSV changes are unchanged. Ticket 12
includes both browser history fixes for Rankings and Compare.
./verify full passed in 278670 ms, including formatting, Clippy, 100 Rust
tests, frontend checks and build, Chromium and 187 tooling tests.
