# Commit each evidence contribution with its permanent identifier

External systems classify observations and aggregate measurements before sending them. Accept one contribution per request using the installation's discovery credential. Commit the four increments and the contribution identifier in one SQLite transaction before acknowledging success so a sender can safely discard its pending copy.

## Consequences

- Retain accepted identifiers indefinitely, even after a reset or deletion. Expiring an identifier would let an old retry restore cleared evidence. Store only the identifier in the registry, without timestamps, sender details, payloads or links to totals or definitions.
- Registry storage grows with accepted contributions. Measure that growth during verification and document the cost for operators.
- Deliver ingestion alongside inspection and reset. Only the operator interface offers reset. Keep CSV export and analytical reports for later work.
