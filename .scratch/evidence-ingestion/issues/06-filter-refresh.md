# 06: Filter and refresh evidence

**What to build:** Let operators narrow the Evidence page and refresh it on demand without losing their place.

Blocked by: 02 Inspect accumulated evidence

Status: claimed

Branch: t3/implement-evidence-ingestion-ticket-06

Base: 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be

User stories: 19, 21, 22, 24

- [x] Combine independent model, condition and evaluation variant filters, include clearly marked archived choices and provide a clear action.
- [x] Distinguish no accumulated evidence from no filter matches. Preserve selections across refresh even when the last matching row disappears.
- [x] Show the last successful refresh time, update manually without polling and retain the previous successful timestamp on failure.
- [x] Exercise filtering, clearing and refresh in desktop and mobile Chromium using synthetic evidence, including an independent change between refreshes.

## Implementation verification

- `./setup --parallel` passed. Before implementation the HTTP test failed on missing filter choices and Chromium failed at the new filter and refresh step.
- Focused HTTP and desktop/mobile Chromium passed. Synthetic independent insertion and removal exercised combined selections, clearing and refresh. An aborted refresh preserved the last successful timestamp.
- `./verify full` passed in 292,531 ms on 7c63ff1 with the feature base current. Formatting, Clippy, 52 Rust tests, frontend checks and build, both Chromium sizes and 174 tooling tests passed.
