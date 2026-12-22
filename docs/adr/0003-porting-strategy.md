# Preserve observable behavior on a fresh Rust installation

The Go application already captures accepted operator workflows and external client contracts. Reach behavioral parity before adding reports, while allowing the Rust implementation to follow Laravel conventions. A fresh installation avoids coupling the Rust schema to Go storage and migration history.

## Consequences

- Preserve discovery, authentication, evidence, validation, error and retry behavior. Discuss breaking changes explicitly during specification and record approved differences.
- Reuse compatible React components and black-box tests selectively. Use Rust types and framework tests for backend behavior. Compare difficult cases against the pinned Go revision using synthetic inputs.
- Keep Go independently runnable as a reference. Rust verification must remain usable without it. Continue product development in Rust after acceptance of parity.

See the [port guide](../port.md) for the reference revision and feature boundaries.
