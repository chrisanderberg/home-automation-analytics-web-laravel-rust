# 15: Replace the synthetic demonstration with the complete analytics walkthrough

**What to build:** Let the operator evaluate rankings, comparison and export together in one repeatable trial driven by actual synthetic evidence.

Blocked by: 03, 08, 09, 10, 12, 13, 14

Status: resolved

Branch: `t3/integrated-analytics-walkthrough` from `feature/analytics-and-reporting` at `5ec5bc31819416e354d2402dd1a8cd320d0ca72c`.

[Analytics and reporting](../spec.md)

User stories: 1, 21, 24, 36, 37, 43, 45

- [x] Retire the hardcoded comparison page and links. Update affected launcher behavior, documentation and verification together. Preserve unrelated experiment and evidence trial journeys.
- [x] Document and exercise the analytics scenario through the real reports. Inspect scores, switch variants to reverse the leader, rerank a filtered population, include archives and inspect exclusions.
- [x] Carry selections into Compare, check summaries, swap variants and reconcile the chart with the table. Download the full CSV while filtered and verify the authenticated export at unchanged state.
- [x] Submit evidence, confirm a stable open report, refresh to observe the change, then stop, reset and restart to recover the original results.
- [x] Verify desktop and mobile journeys, trial isolation, clean installation, Docker replacement with persistent evidence and private diagnostics. Use synthetic data throughout.
- [x] Provide one combined walkthrough for operator acceptance after feature verification and review. Leave main merge and deployment for separate authorization.

## Implementation and verification

Commit `d6324ff2734db905f6ec94f4186b4226ed4ec410` removes the static page, link,
banner selection and model option. A new trial defaults to the empty scenario.
The [combined walkthrough](../../../docs/trial.md#analytics-walkthrough)
uses the analytics scenario and a local authenticated CSV comparison via stdin.

The HTTP check initially received 200 at the retired URL. Chromium detected
the old link and the trial checks caught the obsolete banner and instructions.
The real journey verified a change of leader, reranking, archives, shared ranks,
exclusions, table and chart agreement, full export under filters, stale download
rejection, explicit refresh and restoration after reset.

- `./setup --parallel` passed. The latest feature merge was already up to date.
- `./verify focused tooling test_analytics_trial` passed all three tests in 10515 ms.
- `./verify full` passed in 362199 ms, including 99 Rust tests with HTTP,
  Inertia and OpenAPI coverage, frontend checks and build, Chromium at
  1280×800 and 375×812 and 187 tooling tests.
- `./verify docker` passed in 536844 ms with 6 lifecycle, 9 deployment
  and 16 recovery tests. A fresh installation had no controls. The calculated
  ranking and CSV bytes survived container replacement. Diagnostics checks passed.

Focused and full verification ran within the Docker interval. The ticket stays
claimed for independent CI, reviews, integration and operator acceptance.

## Standards follow-up

Both browser journeys now invoke the trial through one helper that checks the
exit status and scans both output streams for private diagnostics. The export
check requires the exact message and an empty opposite stream on both match
and mismatch. Boolean assertions keep command output out of failure messages.

Temporary synthetic changes to the trial caused the focused walkthrough to
fail for extra stderr on success, extra stdout on mismatch and a private field
name in sender output. All three changes were removed. The timed rerun of
`./verify full` passed in 271831 ms with 99 Rust tests, frontend checks and
build, Chromium journeys and 187 tooling tests. The first run also passed all
suites but the timing wrapper failed afterward.

## Integration

Independent CI passed full and Docker checks for
a032309c0f9f44faef676d3fa7c0a337a505bd2d against
5ec5bc31819416e354d2402dd1a8cd320d0ca72c.
Standards, Spec and CodeRabbit reported zero findings after corrections
to the privacy tests and port guide. The review receipt passed before
and after the feature fast-forward. Operator acceptance remains pending.
