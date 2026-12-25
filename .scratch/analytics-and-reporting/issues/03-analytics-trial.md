# 03: Launch a synthetic analytics trial

**What to build:** Let an operator start an isolated analytics scenario and inspect its synthetic inputs through existing Evidence management before reports are available.

Blocked by: None (can start immediately)

Status: claimed

Branch: `t3/analytics-trial`

Base: feature/analytics-and-reporting at `9b43dc53e58573f7e24bf2dfc96c1f3f1d45f041`

[Analytics and reporting](../spec.md)

User stories: 45

- [ ] Seed Evening lighting with Sunset leading at ±5 minutes and Fixed time at ±30 minutes. Document the expected values from the four totals so the reversal is independently checkable.
- [ ] Include multiple conditions, ties, a filter that changes rank, archived definitions, missing and insufficient evidence, and a pair rankable on just one side. Provide a fresh synthetic submission with a predictable effect.
- [ ] Exercise start, restart, submission and reset through the trial launcher and Evidence view. Restart preserves changes and reset restores the original scenario. Keep other trials and ordinary installations isolated.
- [ ] Keep existing scenarios working until the integrated walkthrough replaces the demonstration. Verify synthetic diagnostics exclude secrets and payloads.
