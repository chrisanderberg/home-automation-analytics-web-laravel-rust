# 14: GitHub Actions and post-merge verification

**What to build:** Independently verify the accepted main revision after publication.

Blocked by: 11

Status: claimed

- [ ] Align hosted checks with full verification and applicable Docker checks using synthetic data. Keep external reviews local.
- [ ] Document the authorized push and monitoring procedure, including how to identify the exact revision and report failure.
- [ ] Exercise success and failure reporting with fixtures. Leave live confirmation to the rehearsal after the first authorized push.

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
