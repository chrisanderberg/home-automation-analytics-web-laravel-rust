# 10: Verify deployment persistence and privacy

**What to build:** Ensure operators can replace the application container and rotate credentials without losing evidence or exposing household information.

Blocked by: 01 Accept an authenticated evidence contribution, 03 Enforce the submission contract

Status: resolved

Branch: t3/implement-issue-10-evidence-ingestion

Base: feature/evidence-ingestion at d09975105fec7b90c7337dcf3632d1ee3f78ba96

User stories: 1, 2, 31, 32

- [x] Submit through authenticated discovery and ingestion, replace the container with the retained volume and verify totals and duplicate recognition persist.
- [x] Rotate the token and restart. Verify the old credential fails, the new credential works for both APIs and previous totals and keys survive. Check unconfigured browser access.
- [x] Exercise successful, rejected and duplicate synthetic requests in Docker. Check logs and diagnostics for disclosure of marker values, credentials, identifiers, payloads and household metadata. Permit only sanitized operational failures.
- [x] Keep verification output and review artifacts free of sensitive material, including on failure.

## Implementation verification

Verified 60c5405897499e42447234e52b4376de3c9ee07e with the feature tip
unchanged from the claimed base. Used `TMPDIR=$HOME/.cache/haa-ci-tmp`
and disposable synthetic installations. `./setup --parallel` passed in
115.83 s.

The diagnostic tests first missed identifier, measurement and request
markers and exposed unexpected acknowledgment or malformed response text.
After the fixes, the focused Docker and failure-output checks passed in
62.26 s with `python3 -B tests/lifecycle.py Privacy.test_experiment_failures_keep_private_fields_out_of_tracebacks Lifecycle.test_experiment_replacement`.
The initial Docker rehearsal also passed in 298.37 s.

The first `./verify full` run failed after 451.71 s during fixture setup
for two Vite tests. An unchanged rerun without concurrent Docker work
passed in 239.75 s, including all 174 tooling tests in 190.575 s.
Clean CI, independent reviews and integration remain with the coordinator.

## Verification after issue 07

Merged feature tip 6b3ff323435287f532423454c453fe05facd9035 into the
ticket branch without conflicts, preserving the original claimed base.
Verified merge 8e23a590fcd7397ddbf18cae628d7b4d8f8cdaba with
`TMPDIR=$HOME/.cache/haa-ci-tmp` and synthetic data. Both focused checks
listed above passed in 221.49 s. The subsequent `./verify full` passed
in 251.69 s, including all 174 tooling tests in 194.148 s.

## Verification after issue 08

Merged feature tip a044b15ed01d350f8cc43ca574f081cea2265d7d without
conflicts, preserving the original claimed base. Verified merge
611a000b82e62443f70f9d674d0b09cab00f779f with synthetic data and
`TMPDIR=$HOME/.cache/haa-ci-tmp`. `./verify full` passed in 321.24 s,
including all 174 tooling tests in 252.206 s.

## Spec review correction

Standards passed. Spec review found that Docker logs and health output
could retain individual rejection codes without any sensitive markers.
The regression failed for all three synthetic examples before the fix.
Docker diagnostics now reject all 17 current API error codes while HTTP
responses retain their contract checks. Startup failures no longer print
captured logs when the expected diagnostic is missing.

Verified f702618998fcf3dc4510c15fcbf878952cb85a6e with the feature tip
unchanged at a044b15ed01d350f8cc43ca574f081cea2265d7d and the claimed
base preserved. With `TMPDIR=$HOME/.cache/haa-ci-tmp`, both focused
checks listed above passed in 48.108 s. `./verify full` passed in
251.31 s, including all 174 tooling tests in 205.805 s. The coordinator
handles CI, re-review and integration.

## Integration

Fast-forwarded feature/evidence-ingestion to
50a125c5f5a80b670ed75c32ed94a129528c6731. Clean CI passed full
verification and Docker checks. Independent Standards and Spec reviews
each reported zero findings. CodeRabbit passed. The review receipt
passed before and after integration.

## Assembled Spec review correction

On feature/evidence-ingestion at ff0bb9b3229b7af51032f5df143dc7126068d33e,
the regression reproduced synthetic private text in unittest reports for
malformed HTTP status lines in both storage growth and recovery. Both
checks now suppress HTTP and value exception details during requests,
reads and decoding. Empty acknowledgment checks report no receipt bytes.

With `TMPDIR=$HOME/.cache/haa-ci-tmp`, `python3 -B tests/deployment.py EvidencePrivacy Deployment.test_evidence_storage_growth`
passed in 16.147 s and `python3 -B tests/recovery.py Recovery.test_restore_evidence_and_duplicate_protection_together`
passed in 16.953 s. `./verify full` passed in 248.53 s, including all
184 tooling tests in 203.696 s.

## Final Standards review correction

Lifecycle requests now use the shared `@private_response()` decorator.
The existing `finally` block still closes the connection.

With `TMPDIR=$HOME/.cache/haa-ci-tmp`, both focused suites passed before
and after the refactor. Afterward, `python3 -B tests/lifecycle.py Privacy`
passed 2 tests in 0.372 s and `python3 -B tests/deployment.py EvidencePrivacy`
passed 1 test in 0.003 s. `./verify full` passed in 249.36 s, including
all 184 tooling tests in 204.193 s.
