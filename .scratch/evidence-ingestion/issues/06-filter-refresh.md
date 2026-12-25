# 06: Filter and refresh evidence

**What to build:** Let operators narrow the Evidence page and refresh it on demand without losing their place.

Blocked by: 02 Inspect accumulated evidence

Status: claimed

Branch: t3/implement-evidence-ingestion-ticket-06

Base: 13e704fefc2ef1b7fc6c0b93cd6cd93e216e09be

User stories: 19, 21, 22, 24

- [ ] Combine independent model, condition and evaluation variant filters, include clearly marked archived choices and provide a clear action.
- [ ] Distinguish no accumulated evidence from no filter matches. Preserve selections across refresh even when the last matching row disappears.
- [ ] Show the last successful refresh time, update manually without polling and retain the previous successful timestamp on failure.
- [ ] Exercise filtering, clearing and refresh in desktop and mobile Chromium using synthetic evidence, including an independent change between refreshes.
