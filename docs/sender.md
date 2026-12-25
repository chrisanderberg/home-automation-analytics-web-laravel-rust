# Send evidence with the v1 API

Start a child shell with `bash`. Run the blocks once, in order, with curl, jq and
`uuidgen` on a private machine. Use a disposable Rust installation on
loopback. The examples **add evidence**. For remote senders use HTTPS
with certificate verification and disable request logging across the
whole path. Keep raw events and household observations on the sender.
Never log credentials, identifiers, names, submissions or rejections.

## Prepare the installation

Follow the [credential setup](../README.md#experiment-discovery-v1).
Discovery and ingestion share one installation-wide `ANALYTICS_API_TOKEN`.
Use random hex from a secret manager (at least 32 characters) and restart
the server after configuring it. A missing or short value disables both
APIs. Restrict browser access separately at the network boundary.

In Controls create **Garden lights**, add model **Sunset** and condition
**Weekday**, and keep **All** and **Default** active. Set the URL below
to the trusted server's loopback origin. Enter the token only at the
hidden prompt. Keep tracing, verbose curl output and terminal recording
off. The Bash builtin sends the header through a pipe, keeping the secret
out of command arguments, shell history and files.

```bash
set +x
set -eo pipefail
umask 077
work=$(mktemp -d)
trap 'unset sender_token; rm -rf -- "$work"' EXIT
api=http://127.0.0.1:8000/api/v1
read_token() {
    unset sender_token
    read -rs -p 'Installation token: ' sender_token
    printf '\n'
    [[ $sender_token =~ ^[0-9a-fA-F]{32,}$ ]]
}
request() {
    printf 'Authorization: Bearer %s\n' "$sender_token" |
        curl -q -sS --noproxy '*' --max-time 20 -H @- \
            -H 'Content-Type: application/json' "$@"
}
read_token
```

## Discover permanent identifiers

Look up the experiment on this installation. Expect 200. The filter
requires an active control and exactly one active match for each name.
Stop and check the configuration if any lookup fails. Readiness alone
doesn't tell you whether evidence is arriving.

```bash
discover() {
    request --fail --data-binary '{"name":"Garden lights"}' \
        "$api/experiments/lookup" > "$work/experiment"
}
discover
for condition in All Weekday; do
    jq -e --arg condition "$condition" '
        def active($name):
            map(select(.name == $name and .archived == false)) |
            if length == 1 then .[0].id else error("check experiment") end;
        {control_id: ([.control] | active("Garden lights")),
         model_id: (.models | active("Sunset")),
         condition_id: (.conditions | active($condition)),
         variant_id: (.variants | active("Default")),
         acceptable_ms: 1250, unacceptable_ms: 0,
         to_acceptable: 1, to_unacceptable: 0}
    ' "$work/experiment" > "$work/$condition"
done
```

Pin these UUIDs. Renames preserve them. A replacement with the old name
gets a different identifier. Never resolve pending work by name again.

## Count one interval in both conditions

Classify outside the app for each evaluation variant. Here a user changed
the state from unacceptable to acceptable once (`to_acceptable`), then
it held acceptable for 1.25 seconds. The reverse user action increments
`to_unacceptable`. Supply whole milliseconds in each state. Send increments
since the last batch, never lifetime totals. Each measurement is independent.
You can send only transitions or only durations by setting the others to
zero. At least one increment must be positive.

The whole interval qualifies for both **All** and **Weekday**. Send it
in full twice with distinct random UUIDv4 keys. Nothing is inferred.
Summing across overlapping conditions would double-count time. Coordinate
senders so only one reports each observation for a given combination.

In production persist each pending body and key together before sending.
Retain them across crashes. This disposable example uses temporary files
and shell variables that disappear on exit.

```bash
submit() {
    request -D "$work/headers" -H "Idempotency-Key: $1" --data-binary "@$2" \
        -w '\nHTTP %{http_code}\n' "$api/evidence"
}
all_key=$(uuidgen -r)
weekday_key=$(uuidgen -r)
submit "$all_key" "$work/All"
```

Expect **204** with an empty body. All four additions and the key have
committed together. Now discard the first Weekday response to simulate
a lost acknowledgment, then retry the same contribution.

```bash
submit "$weekday_key" "$work/Weekday" > /dev/null
submit "$weekday_key" "$work/Weekday"
```

Expect **409** with `{"error":"duplicate_contribution"}`. Retire your own
pending copy on either 204 or this duplicate confirmation. The registry
checks the key alone, installation-wide and case-insensitively, before
the body or combination. A duplicate proves neither matching contents
nor that totals still exist. Investigate an unexpected key collision.

## Correct a rejected contribution

Try a separate transition-only increment. First send broken JSON, then
a complete object with all zeros, then correct the missing count.

```bash
next_key=$(uuidgen -r)
printf '{' > "$work/next"
submit "$next_key" "$work/next"
jq '.acceptable_ms = 0 | .to_acceptable = 0' "$work/All" > "$work/next"
submit "$next_key" "$work/next"
jq '.acceptable_ms = 0' "$work/All" > "$work/next"
submit "$next_key" "$work/next"
```

Expect 400 `malformed_json`, 422 `invalid_payload`, then 204. A definitive
first rejection leaves all totals unchanged and the key available.
After an uncertain outcome always retry the **unchanged** contribution.

Send exactly one JSON object of at most 4,096 bytes. Include each of the
eight fields above exactly once. Each increment must be an unquoted
integer from 0 through 9223372036854775807. Avoid nulls, booleans,
fractions and exponent notation. In JavaScript keep large counters as
`BigInt` from the start. Above `Number.MAX_SAFE_INTEGER`, converting to
`Number` can silently round. Use a lossless JSON serializer that emits
bare decimal integers. Ordinary `JSON.stringify` rejects BigInt and
stringifying the digits as strings produces invalid increments. The jq
arithmetic examples here use only small values.

Read the single `error` field using the [OpenAPI contract](openapi.json).
After a temporary failure, run `grep -i '^retry-after:' "$work/headers"`
before the next submission to see the delay.

| HTTP and error | Sender action |
| --- | --- |
| 400 `missing_idempotency_key`, `invalid_idempotency_key` | Supply exactly one valid UUIDv4 header. |
| 400 `malformed_json` | Fix JSON syntax. |
| 401 `unauthorized` | Check the single Bearer credential and rotation state. |
| 413 `payload_too_large`, 415 `unsupported_media_type` | Check byte size and use `application/json`. |
| 422 `invalid_payload` | Check fields, types, ranges and at least one positive increment. |
| 422 `invalid_combination` | Check identifier existence, kind and ownership. Never redirect retired IDs. |
| 422 `inactive_combination` | Consult the operator about reactivating the same archived control or definition. |
| 422 `aggregate_overflow` | One addition would exceed the signed 64-bit limit. Reconcile with the operator before retrying. No partial addition occurred. |
| 503 `discovery_unavailable` | Configure the installation credential and restart. |
| 503 `temporarily_unavailable` | Read the `Retry-After` response header and wait at least that many seconds (currently 5) before retrying with the original key. |
| 500 `internal_error`, timeout or lost response | Keep the original key and body. Retry with increasing delays and jitter. |

## Rotate without losing retries

Pause senders. Replace the server secret with fresh random hex and
[restart or recreate the app](../README.md#experiment-discovery-v1)
with its existing storage. Run the following in the same shell. Expect
401 with the old token, then successful discovery and 409 with the new
token. Rotation preserves totals and accepted keys. Distribute the new
credential privately to all senders before resuming. Run this block one line
at a time so the prompt reads only the new token.

```bash
submit "$all_key" "$work/All"
read_token
discover
submit "$all_key" "$work/All"
exit
```

## Coordinate a reset

Pause collection across all senders and drain or reconcile pending work
before the operator confirms a reset in the browser. Resume with fresh
intervals. Accepted keys remain duplicates after archive, reset or
deletion. A previously unseen delayed contribution can still count after
reset if eligible. Restoring an older backup can lose later keys and
totals, so reconcile with the operator before replaying anything.
