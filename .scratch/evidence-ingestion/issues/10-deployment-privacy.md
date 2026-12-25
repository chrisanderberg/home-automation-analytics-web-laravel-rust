# 10: Verify deployment persistence and privacy

**What to build:** Ensure operators can replace the application container and rotate credentials without losing evidence or exposing household information.

Blocked by: 01 Accept an authenticated evidence contribution, 03 Enforce the submission contract

Status: in-progress

Branch: t3/implement-issue-10-evidence-ingestion

Base: feature/evidence-ingestion at d09975105fec7b90c7337dcf3632d1ee3f78ba96

User stories: 1, 2, 31, 32

- [ ] Submit through authenticated discovery and ingestion, replace the container with the retained volume and verify totals and duplicate recognition persist.
- [ ] Rotate the token and restart. Verify the old credential fails, the new credential works for both APIs and previous totals and keys survive. Check unconfigured browser access.
- [ ] Exercise successful, rejected and duplicate synthetic requests in Docker. Check logs and diagnostics for disclosure of marker values, credentials, identifiers, payloads and household metadata. Permit only sanitized operational failures.
- [ ] Keep verification output and review artifacts free of sensitive material, including on failure.
