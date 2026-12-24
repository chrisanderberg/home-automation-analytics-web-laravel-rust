# 06: Authenticated control discovery

**What to build:** Let authenticated integrations list all controls and resolve a name to its current holder through read-only v1 discovery.

Blocked by: 01

Status: ready-for-agent

User stories: 30, 31, 34, 35, 36

- [ ] List only identifiers, display names and archive states, including archived controls. Use the same normalized name matching as management. Keep names out of URLs and distinguish missing from archived matches.
- [ ] Use one installation-wide ANALYTICS_API_TOKEN without a default. Missing or shorter than 32 characters permits startup but disables discovery with 503. Reject missing, invalid or ambiguous credentials with 401 and a bearer challenge before lookup when configured.
- [ ] Keep browser management independent and the framework version endpoint separate. Document generation and restart-based rotation. Keep credentials out of URLs, browser code, logs, stored application data and version control.
- [ ] Test actual HTTP responses for empty and populated collections, archived fixtures, malformed input, unknown names, authentication precedence and rotation. Old credentials stop working and identifiers survive.
