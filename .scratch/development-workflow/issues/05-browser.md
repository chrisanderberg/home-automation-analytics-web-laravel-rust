# 05: Playwright browser testing

**What to build:** Exercise the running application in Chromium through a repeatable operator journey.

Blocked by: 02, 03

Status: resolved

- [x] Use isolated synthetic state and exercise desktop and mobile viewports, keyboard access and visible results.
- [x] Run one journey on demand and include the suite in full verification. Support a supplied application URL for deployment checks.
- [x] Force a failure and verify cleanup and useful private diagnostics without secrets or request payloads.

## Comments

- Claimed on workflow/05 at 62708ab after 02 and 03 resolved. Verify the public CLI for exit status and cleanup and the running app in Chromium for visible keyboard and viewport behavior.

Setup now installs locked Playwright and the matching Chromium headless
shell in this checkout. The welcome journey reads the starter heading,
checks horizontal fit and follows keyboard focus through the three visible
links without opening them. A temporary loopback application uses a fresh
key, migrated SQLite file and built assets. The supplied URL mode targets
a caller-owned synthetic deployment. See [browser verification](../../../docs/browser.md).

Red checks caught the missing Chromium installation and full-suite step,
unsupported focused browser command, missing journey runner, unsupported
supplied URL and unknown filter handling. A deliberately incorrect tab
order failed at Documentation and exposed the URL in the command echo.
The corrected runner passes the URL via the environment. The forced failure
test now passes, verifying nonzero exit, step diagnostics, marker and URL
exclusion, a closed listener and empty temporary storage.

At base 62708ab, ./setup --parallel and ./verify focused browser welcome
passed. Both local and supplied synthetic application runs exercised
1280×800 and 375×812. ./verify full passed formatting, strict Clippy,
Rust tests, frontend types and checks, production build, Chromium and
29 tooling tests. Independent reviews and integration remain with the
coordinator. Independent local CI and review enforcement await their
bootstrap tickets.

Standards review of 70a8313 found duplicated browser command setup (low).
Both CLI tests now share run_welcome(url, **env), with the synthetic
environment overrides confined to the forced failure case. ./verify full
passed again, including Chromium and all 29 tooling tests. Spec review
was interrupted. Fresh Standards and Spec reviews remain pending.

Integrated 7de57ecc819710fbbfd07fff122ac553621ff459 into
feature/development-workflow by fast-forward from 62708ab. All three
criteria verified, including desktop and mobile keyboard navigation,
focused and full runs, supplied URL support and cleanup with private
diagnostics after forced failure. ./verify full passed including Chromium
and 29 tooling tests. Independent Standards and Spec reviews each returned
zero findings on the integrated candidate. CodeRabbit completed with zero
findings and passed at the info threshold. Independent local CI and project
review enforcement await later bootstrap tickets.
