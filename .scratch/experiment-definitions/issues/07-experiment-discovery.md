# 07: Discover definitions and experiments

**What to build:** Resolve one definition precisely or retrieve a control and its complete experiment in a single authenticated request.

Blocked by: 02, 04, 06

Status: claimed

User stories: 31, 32, 33, 34, 35, 36

- [ ] Resolve by control identifier, type and normalized name. Never substitute a similarly named entry from another scope. Distinguish a missing result from an archived entry and return parent suspension independently.
- [ ] Resolve an experiment by control name, returning identifiers, display names and independent archive states for the control and all three groups, including empty groups and retired entries.
- [ ] Apply the v1 discovery authentication and privacy rules before lookup. Keep names out of URLs and exclude evidence, descriptions and write operations.
- [ ] Verify via HTTP with synthetic missing, mismatched, malformed, archived and reused names. Confirm current-holder lookup and stable identifiers using equivalent synthetic scenarios from Go.

## Comments

Claimed on t3/experiment-discovery at feature/experiment-definitions base 2a79cc87bb7f32147d17917021533232dc549d3e. Approved HTTP/JSON tests cover lookup scope, privacy, lifecycle and response shape. Browser rendering is outside this API change.
