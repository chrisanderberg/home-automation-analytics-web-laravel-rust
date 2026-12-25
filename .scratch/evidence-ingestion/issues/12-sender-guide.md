# 12: Publish the sender integration guide

**What to build:** Enable an integration author to connect a sender using executable synthetic examples and the versioned OpenAPI contract.

Blocked by: 03 Enforce the submission contract, 04 Enforce experiment lifecycle during ingestion, 05 Guarantee safe concurrent submissions and retries

Status: claimed

Branch: t3/evidence-ingestion-issue-12

Base: feature/evidence-ingestion at d09975105fec7b90c7337dcf3632d1ee3f78ba96

User stories: 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 30, 31

- [ ] Walk through secure credential handling and rotation, discovery of installation-specific identifiers, explicit contributions to overlapping conditions and a successful submission using curl.
- [ ] Explain whole milliseconds, transition directions, independent increments and lossless JavaScript handling. Show how to distinguish malformed input, inactive or invalid references and overflow.
- [ ] Demonstrate a lost acknowledgment, safe same-key retry, duplicate meaning, retry delays and correction of rejected requests. Explain delayed submissions after reset and sender coordination.
- [ ] Exercise examples against an isolated Rust installation and check expected responses against OpenAPI. Keep secrets out of shell history and output. Require no client library.
