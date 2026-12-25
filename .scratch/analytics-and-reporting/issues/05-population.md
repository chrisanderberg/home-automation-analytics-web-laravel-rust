# 05: Customize the report population

**What to build:** Let an operator focus Rankings on a question or include historical definitions without reactivation.

Blocked by: 01

Status: claimed

Branch: t3/population-analytics

Base: feature/analytics-and-reporting at f07769e7263587dfd1bca618123db4fe866f9d68

[Analytics and reporting](../spec.md)

User stories: 4, 16, 17, 18, 19, 20

- [ ] Offer model and condition multi-select with Select all, Clear and Restore defaults. Recompute the full selected cross product and global ranks. Identify custom populations and eligible counts.
- [ ] Identify archived exclusions, allow archived models, conditions and variants to be explicitly selected and label them throughout. Preserve reporting on prominently labeled archived controls.
- [ ] Prompt on explicit empty selections. Link missing definitions to Experiment, explain absent active options and retain a matrix when all evidence is absent.
- [ ] Verify population changes through HTTP and desktop and mobile Chromium, including a weekend-only rerank, archived-only options and restoration of active defaults.
