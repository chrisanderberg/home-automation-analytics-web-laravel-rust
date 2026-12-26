# Preserve observable behavior on a fresh Rust installation

Status: Historical. The initial port is complete. This Rust project now defines product behavior.

The Go application already captures accepted operator workflows and external client contracts. Plan and deliver equivalent Rust features before adding reports, while allowing the Rust implementation to follow Laravel conventions. A fresh installation avoids coupling the Rust schema to Go storage and migration history.

## Consequences

- Preserve the agreed outcomes of discovery, authentication, evidence submission, validation, errors and retries. No clients depend on the unfinished Go API, so behavioral parity allows changes to the wire format. Document intentional differences during specification.
- Reuse compatible React components and black-box tests selectively. Use Rust types and framework tests for backend behavior. Read the pinned Go source for edge cases during planning. Verify the agreed Rust behavior independently with synthetic inputs.
- Use the approved Rust specification and operator acceptance to determine completion. No cross-implementation verification is required.

See the [port guide](../port.md) for the reference revision and feature boundaries.
