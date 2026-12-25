# 13: Expose authenticated CSV downloads through the API

**What to build:** Let an external client retrieve the same full control CSV through the versioned evidence CSV endpoint using the existing installation token.

Blocked by: 02

Status: claimed

Branch: t3/implement-csv-api

Base: f07769e7263587dfd1bca618123db4fe866f9d68

[Analytics and reporting](../spec.md)

User stories: 38, 39, 40, 42, 43, 44

- [ ] Support GET /api/v1/controls/{control_id}/evidence.csv with the shared export behavior and documented CSV attachment response. Describe authentication, schema and errors in OpenAPI.
- [ ] Enforce the existing API authentication precedence and error conventions for unavailable configuration, invalid credentials and unknown controls. Keep credentials out of the browser, URLs and diagnostics.
- [ ] Verify public HTTP exchanges against OpenAPI, including archive access, control isolation, a header-only download and identical CSV bytes across interfaces for unchanged data.
