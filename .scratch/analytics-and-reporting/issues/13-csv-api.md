# 13: Expose authenticated CSV downloads through the API

**What to build:** Let an external client retrieve the same full control CSV through the versioned evidence CSV endpoint using the existing installation token.

Blocked by: 02

Status: resolved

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

### Review follow-up

Freezing the reader clock reproduced the generation-time assertion failure.
The lifecycle test now advances that clock one second after submission and
again after reset. Both refreshed reports must advance exactly 1000 ms.
The focused test passed with the existing snapshot checks intact.

Inertia core 3.11.0 waits for the restored page swap before dispatching
history navigation. The React 3.11.0 adapter uses flushSync for that swap,
so the restored page installs its layout effect with the target URL in
time. Both Chromium sizes confirmed that after switching to Strict and
adding evidence for Default, Back requested the Default URL and showed
75.00%. Forward requested the Strict URL and showed 0.00%. The existing
hook needed no change.

`./verify full` passed in 269767 ms, including formatting, Clippy, 100 Rust
tests, frontend checks and build, both Chromium sizes and 187 tooling tests.

## Integration

Spec line 106 requires exact display names. Tests cover formula-like
prefixes and the download warning advises importing text columns as
text. Spec line 84 requires selection carry-over from Rankings to Compare.
Reverse navigation falls outside that requirement. Standards, Spec and
CodeRabbit each reported zero findings on re-review.

Independent CI passed full and Docker checks for
`d584237eca9180b5c60051713b6cda50285a4090` against
`5fa39f645ef3596522d79930875135be96a48e6c`. The review receipt passed
before and after the fast-forward to `feature/analytics-and-reporting`.
