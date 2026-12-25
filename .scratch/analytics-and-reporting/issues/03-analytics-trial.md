# 03: Launch a synthetic analytics trial

**What to build:** Let an operator start an isolated analytics scenario and inspect its synthetic inputs through existing Evidence management before reports are available.

Blocked by: None (can start immediately)

Status: resolved

Branch: `t3/analytics-trial`

Base: feature/analytics-and-reporting at `9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041`

[Analytics and reporting](../spec.md)

User stories: 45

- [x] Seed Evening lighting with Sunset leading at ±5 minutes and Fixed time at ±30 minutes. Document the expected values from the four totals so the reversal is independently checkable.
- [x] Include multiple conditions, ties, a filter that changes rank, archived definitions, missing and insufficient evidence, and a pair rankable on just one side. Provide a fresh synthetic submission with a predictable effect.
- [x] Exercise start, restart, submission and reset through the trial launcher and Evidence view. Restart preserves changes and reset restores the original scenario. Keep other trials and ordinary installations isolated.
- [x] Keep existing scenarios working until the integrated walkthrough replaces the demonstration. Verify synthetic diagnostics exclude secrets and payloads.

## Implementation and verification

- Added an opt-in analytics scenario in the trial launcher only. It uses the existing private trial database, local sender and retry lifecycle. The synthetic demonstration and ordinary startup are unchanged.
- Documented the four totals, independent calculation, ranking examples and fresh submission in [the trial guide](../../../docs/trial.md). The analytics tests inspect the rendered Evidence page through HTTP. Report UI and Docker acceptance remain with ticket 15.
- Red checks rejected the unknown scenario, then exposed missing archived evidence and an unavailable sender. Both focused tests passed with the seeded examples, including simultaneous trials, restart, duplicate retry, reset and diagnostic privacy checks.
- `./setup --parallel`, `./verify focused tooling test_analytics_trial`, `./verify full` and `git diff --check` passed. Full verification included 85 Rust tests, frontend checks and build, desktop and mobile Chromium, and 187 tooling tests.
- Feature merge was already up to date at the recorded base.

## Review follow-up

- Confirmed the **Clear filters** label in Evidence and added that step after inspecting Exact so the updated Sunset row remains visible.
- Shared the sender assertions across both scenarios. A temporary successful exit for **Nothing to retry** caused the analytics test to fail as expected. Restored the launcher and verified both success and failure cases.
- Focused tooling checks for `test_analytics_trial` and `test_evidence_sender`, `./verify full` (187 tooling tests) and `git diff --check` passed. The feature branch remains at the recorded base.

## Integration

Independent CI passed after the sender assertion and walkthrough fixes.
Standards, Spec and CodeRabbit each reported zero findings. Review receipts
passed before and after the local fast-forward of `feature/analytics-and-reporting`
to `291ba0f826e4839b4a822d9da80a9ef692a237ac`.
