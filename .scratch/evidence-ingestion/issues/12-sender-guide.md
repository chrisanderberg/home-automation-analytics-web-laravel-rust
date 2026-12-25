# 12: Publish the sender integration guide

**What to build:** Enable an integration author to connect a sender using executable synthetic examples and the versioned OpenAPI contract.

Blocked by: 03 Enforce the submission contract, 04 Enforce experiment lifecycle during ingestion, 05 Guarantee safe concurrent submissions and retries

Status: resolved

Branch: t3/evidence-ingestion-issue-12

Base: feature/evidence-ingestion at d09975105fec7b90c7337dcf3632d1ee3f78ba96

User stories: 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 30, 31

- [x] Walk through secure credential handling and rotation, discovery of installation-specific identifiers, explicit contributions to overlapping conditions and a successful submission using curl.
- [x] Explain whole milliseconds, transition directions, independent increments and lossless JavaScript handling. Show how to distinguish malformed input, inactive or invalid references and overflow.
- [x] Demonstrate a lost acknowledgment, safe same-key retry, duplicate meaning, retry delays and correction of rejected requests. Explain delayed submissions after reset and sender coordination.
- [x] Exercise examples against an isolated Rust installation and check expected responses against OpenAPI. Keep secrets out of shell history and output. Require no client library.

## Implementation and verification

The initial walkthrough check found no executable guide. Added the
[sender guide](../../../docs/sender.md) and linked it from the README.
No application code or client library changed.

Ran all six Bash blocks against a disposable loopback Rust installation
with synthetic definitions and a migrated SQLite database. Checked
discovery and response bodies against v1 OpenAPI. Confirmed empty 204,
duplicate recognition after losing a response, malformed JSON and all-zero
rejections followed by successful same-key correction. Restarting with a
new credential rejected the old token and preserved duplicate recognition.
Additional HTTP checks distinguished invalid, inactive and overflowing
contributions and verified a five-second Retry-After under contention.
The combined walkthrough and error checks passed in 6.722 s.

With TMPDIR set to $HOME/.cache/haa-ci-tmp, `./setup --parallel` passed
in 118.62 s. The feature tip remained at the claimed base before
`./verify full`, which passed on cb96cfc in 443.15 s including 78 Rust
tests, frontend checks and build, Chromium and 174 tooling tests.

## Verification after reset and recovery changes

Merged `feature/evidence-ingestion` at `cf643b3e17ee6555bc76d380e51eb74149023e38`
into the ticket branch at `510e070`. The original claim base is unchanged.
The sender guide remains accurate and required no edits.

All six Bash blocks passed on a disposable loopback Rust installation
with synthetic definitions, including response checks against v1 OpenAPI
and credential rotation (0.513 s). The full walkthrough with reset and
snapshot checks took 0.680 s. After reset the accepted key remained a
duplicate, the other condition retained its totals and a delayed contribution
with a fresh key counted. Restoring a stopped SQLite snapshot preserved
the earlier key and allowed the later contribution exactly once.

With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `./verify full` passed on `510e070`
in 242.04 s, including 85 Rust tests, frontend checks and build, Chromium
and 174 tooling tests (183.949 s). `git diff --check` passed.

## Integration

Clean CI passed full verification for `78977b41c5d92e3efff6165174e03d694bc797d5`.
CI did not select Docker for this documentation change. Independent Standards
and Spec reviews each reported zero findings. CodeRabbit passed. The review
check passed before and after fast-forwarding `feature/evidence-ingestion`.
