# Deploy a single application container with persistent SQLite storage

A household operator needs simple installation and recovery on a private network. Use Docker Compose to run one native Rust application with compiled frontend assets and one SQLite volume. A single writer installation avoids coordinating replicas or maintaining separate database, queue and asset services.

## Consequences

- Support one application instance per volume. Run migrations before serving requests and test replacement with retained data. Keep consistent, independently restorable backups.
- Use the Compose restart policy `unless-stopped` to recover after process exits and daemon restarts. The operator accepts retries after startup failures. Each failed key check or migration must exit before serving. Stop the service manually to halt retries or perform maintenance.
- Default to loopback. Remote browser access requires an authenticated network boundary or application authentication and HTTPS. Retain the shared operator dataset and separate installation token for external systems.
- Keep secrets outside the image. Disable debug output, request logging and external telemetry in production. Test for disclosure using synthetic markers.
- Build locally. Defer registry publishing, standalone binary distribution and other database engines until a concrete need justifies them.
