# 04: SQLite isolation and concurrency testing

**What to build:** Exercise realistic persistence and contention without touching development data.

Blocked by: 01

Status: claimed

- [ ] Retain isolated in-memory HTTP tests and provide disposable file-backed databases for independent connections.
- [ ] Test migrations, rollback, competing writers and reopen after restart using deterministic synthetic records.
- [ ] Verify parallel cleanup on success and failure and compare development state before and after.

## Comments
Claimed by workflow/04 at bac876d.
