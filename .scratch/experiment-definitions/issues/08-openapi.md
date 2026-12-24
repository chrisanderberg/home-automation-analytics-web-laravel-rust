# 08: Verified OpenAPI documentation

**What to build:** Give integrators an OpenAPI contract that CI verifies against the running discovery behavior.

Blocked by: 07

Status: claimed

User stories: 30, 31, 32, 33, 34, 35, 36

- [ ] Document every v1 discovery operation, bearer authentication, request constraints, response fields and errors. Include synthetic examples, versioning policy and intentional differences from Go.
- [ ] Exercise actual HTTP operations for valid and invalid requests, missing configuration, credential errors, absent results, empty collections and independent archive states. Compare requests, statuses and response shapes with the documented contract.
- [ ] Demonstrate that a deliberate contract mismatch fails verification, then restore agreement. Run the check through existing local and hosted CI paths without depending on Go or real credentials.

## Comments

Claimed on t3/experiment-openapi-tests at feature/experiment-definitions base 48519f03d1d38da235b24ccbfb90b3032e9c7085. Approved HTTP JSON tests compare synthetic discovery exchanges with OpenAPI. They exclude deployment and browser behavior.
