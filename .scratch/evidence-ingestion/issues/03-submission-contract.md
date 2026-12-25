# 03: Enforce the submission contract

**What to build:** Give senders a precise OpenAPI contract and actionable errors for invalid contributions without consuming their keys.

Blocked by: 01 Accept an authenticated evidence contribution

Status: resolved

Branch: t3/evidence-ingestion-03-tests

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 3, 6, 7, 9, 14, 17

- [x] Require exactly one UUIDv4 key and an application/json object with the four permanent UUID references and four increment fields specified in the parent contract, each exactly once. Reject missing, repeated, extra, null or incorrectly typed fields.
- [x] Accept independent nonnegative integer increments up to 9,223,372,036,854,775,807 with explicit zeros and at least one positive value. Reject coercion, decimals and exponents. Roll back all increments and key registration on overflow of any total.
- [x] Distinguish missing or invalid keys and malformed JSON (400), oversized body (413), unsupported media type (415), and invalid payload or aggregate overflow (422). Return stable single-field JSON errors without echoing submitted values. Preserve duplicate precedence.
- [x] Publish the versioned operation in OpenAPI with authentication, examples, constraints and responses. Compare real Rust HTTP exchanges to the contract, including the 4,096 and 4,097 byte boundaries, maximum integers and successful reuse of a rejected key.

## Implementation and verification

The authenticated middleware checks the key before reading the body. Laravel's route size limit would reject large retries before middleware runs, so this route applies a 4,096-byte streaming limit after duplicate recognition using the already locked http-body-util crate. The original JSON must contain discovery-format UUID strings. Existing typed validation and atomic addition remain in place.

The HTTP tests first observed 204 for 4,097 bytes, a framework diagnostic for malformed JSON and 204 for a compact UUID. The OpenAPI test first failed on the absent key parameter. All 32 focused discovery and evidence tests then passed. The contract includes the lifecycle and contention responses assigned to 04 and 05.

Setup passed with parallel builds. The first full verification stopped after 39.582 s on OpenAPI formatting. Applied the project formatter to that file.

The second `./verify full` passed in 259.42 s with formatting, Clippy, 65 Rust tests, frontend type and style checks, build, desktop and mobile Chromium and 174 tooling tests. The feature tip remained at the claimed base. Clean CI, independent reviews and integration remain with the coordinator.

Merged feature/evidence-ingestion at e03b3d7b9ae27b2f91e9495961865599113f3ecc
into 4fd512a, keeping both the strict submission tests and the lifecycle suite.
The existing OpenAPI HTTP test first saw invalid_combination for an archived
control on 03 alone. With 04 merged it verified the exact inactive_combination
response against the documented 422 schema and reused the key successfully
after reactivation.

With TMPDIR set to $HOME/.cache/haa-ci-tmp, `./verify full` passed in
240717 ms, including formatting, strict Clippy, Rust tests, frontend checks
and build, desktop and mobile Chromium and 174 tooling tests. Clean CI and
reviews remain with the coordinator.

## Spec review follow-up

The HTTP regression test reproduced 400 malformed_json for 129 nested arrays
(258 bytes). On Laravel input failure, the middleware now checks UTF-8 and
uses serde_json's iterative IgnoredAny syntax check within the existing
4,096-byte limit. Laravel's nesting limit remains enabled. The complete
array returns 422 invalid_payload, the same array missing its final bracket
returns 400 malformed_json and a valid submission reuses the key successfully.

The focused HTTP test passed after the fix. The feature tip e03b3d7 was
already merged before verification. With TMPDIR set to $HOME/.cache/haa-ci-tmp,
`./verify full` passed in 305455 ms, including all 174 tooling tests.

## Ticket 05 integration

Merged feature/evidence-ingestion at 88048cff49024a8ed9000163d884c31bb8ad11d4
into b3ac128. The busy-writer HTTP test reproduced 500 with the old mapping.
Both database paths now preserve 05's contention handling. The HTTP test
validates the 503 body and five-second Retry-After against OpenAPI.
Disabled configuration and registry failure omit Retry-After.

The buffered test client cannot simulate a read failure. A router test uses
the already locked Tower crate as a dev dependency to send a failing body.
It caught a deliberately substituted 400 and passed with 03's sanitized
500 internal_error, no Retry-After and successful reuse of the key.

With TMPDIR set to $HOME/.cache/haa-ci-tmp, all 45 discovery and evidence
tests passed in 14.060 s. `./verify full` passed in 272.97 s, including
174 tooling tests in 210.227 s. Clean CI, reviews and integration remain
with the coordinator.

## Ticket 09 integration

Merged feature/evidence-ingestion at 1fd92a3854d76f59bf62f7fb64eeabdccdee9720
into 3c0fdfb without conflicts. The original ticket base remains unchanged.
With TMPDIR set to $HOME/.cache/haa-ci-tmp, `./verify full` passed on
97617a7 in 237.393 s, including 174 tooling tests in 194.735 s.
Clean CI, reviews and feature integration remain with the coordinator.

## Feature integration

Fast-forwarded feature/evidence-ingestion to bef45286755b9d6c66dfcfc1a97a62d9dc82e30b.
Clean CI passed full verification and Docker checks. Standards and Spec
each reported zero findings. CodeRabbit passed. Review checks passed
before and after integration.
