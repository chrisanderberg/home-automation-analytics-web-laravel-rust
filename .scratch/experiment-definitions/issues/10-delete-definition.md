# 10: Safely delete individual definitions

**What to build:** Remove an eligible model, condition or evaluation variant after confirming permanent identifier retirement.

Blocked by: 09

Status: claimed

Base: feature/experiment-definitions b3c3fddb63e58e1d021f91b2c0f746358b4bb875

Branch: t3/delete-experiment-definition

User stories: 10, 11, 16, 23, 24, 25, 26, 29

- [ ] Allow cancellation without changes. Disable protected deletion with an explanation. Treat archived entries, All and Default like any other definition.
- [ ] Atomically enforce ownership, confirmation, current identity, name freshness and evidence checks on direct requests. Require fresh confirmation after a rename. Reject evidence arriving after the dialog opened.
- [ ] Retire the identifier, release the name and update counts and missing types. Never recreate removed defaults or reuse a deleted identifier.
- [ ] Test stale, unauthorized-scope, unconfirmed, protected and cleared cases over HTTP. Exercise cancellation, rejection, confirmation and reload on desktop and mobile.
