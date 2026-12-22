# 14: GitHub Actions and post-merge verification

**What to build:** Independently verify the accepted main revision after publication.

Blocked by: 11

Status: resolved

- [x] Align hosted checks with full verification and applicable Docker checks using synthetic data. Keep external reviews local.
- [x] Document the authorized push and monitoring procedure, including how to identify the exact revision and report failure.
- [x] Exercise success and failure reporting with fixtures. Leave live confirmation to the rehearsal after the first authorized push.

## Comments

Claimed on workflow/14 at 5f09f2a. Agreed boundaries are the hosted
workflow and post-push reporting with synthetic run fixtures.

The original hosted workflow failed the local YAML contract check for
main-only publication. The revised workflow passed the read-only checkout,
main push and ordered setup, full and Docker command checks. Pull requests
retain full verification. Reviews stay local. Documented the authorized
main refspec, SHA confirmation and monitoring in README.md.

The first reporting fixture exposed the missing command. Failure cases
then returned success, and unconfirmed cases lacked a distinct exit code.
All three focused tests now pass with synthetic GitHub CLI results.
./setup --parallel ran four migrations and verified HTTP 200.
./verify full passed both Chromium viewports and 49 tooling tests.
Committed ticket CI, reviews and integration remain pending. Live Actions
confirmation belongs to the first authorized push rehearsal.

Disposable CI passed at 99fd7cb. Independent Standards and Spec reviews
both identified a race between checking main and resolving its push source.
The documented refspec now pins the authorized SHA, retaining the local
main check before publication and remote tip check afterward. Unbraced
expansion lost the colon and first letter of refs in zsh. The braced
form produced the exact refspec with synthetic Git commands under sh,
bash and zsh. No push was made. Full verification passed again with
49 tooling tests. Fresh committed CI and reviews remain pending.

Integrated 533c1d65dad8850e857423e1d1302cd7754125ee into
feature/development-workflow by fast-forward from 5f09f2a. Full verification
and disposable ticket CI passed. The receipt matched the candidate and
target tip under the integration lock. Independent Standards and Spec
reviews each reported zero findings. CodeRabbit passed at the info
threshold with zero findings. Verified hosted full and Docker check
selection, local-only reviews, the documented SHA-pinned push and
monitoring procedure, and synthetic success, failure and unconfirmed
reports. Live Actions confirmation awaits the first authorized push.
