# 03: Enforce the submission contract

**What to build:** Give senders a precise OpenAPI contract and actionable errors for invalid contributions without consuming their keys.

Blocked by: 01 Accept an authenticated evidence contribution

Status: claimed

Branch: t3/evidence-ingestion-03-tests

Base: feature/evidence-ingestion at eee610e91a278bb4bf04bbe3f8647f2de9901f09

User stories: 3, 6, 7, 9, 14, 17

- [ ] Require exactly one UUIDv4 key and an application/json object with the four permanent UUID references and four increment fields specified in the parent contract, each exactly once. Reject missing, repeated, extra, null or incorrectly typed fields.
- [ ] Accept independent nonnegative integer increments up to 9,223,372,036,854,775,807 with explicit zeros and at least one positive value. Reject coercion, decimals and exponents. Roll back all increments and key registration on overflow of any total.
- [ ] Distinguish missing or invalid keys and malformed JSON (400), oversized body (413), unsupported media type (415), and invalid payload or aggregate overflow (422). Return stable single-field JSON errors without echoing submitted values. Preserve duplicate precedence.
- [ ] Publish the versioned operation in OpenAPI with authentication, examples, constraints and responses. Compare real Rust HTTP exchanges to the contract, including the 4,096 and 4,097 byte boundaries, maximum integers and successful reuse of a rejected key.
