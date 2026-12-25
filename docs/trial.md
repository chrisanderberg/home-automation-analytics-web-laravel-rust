# Synthetic operator trials

Run `./setup --parallel` in a dedicated Linux checkout of the candidate.
Run `./verify full` and finish review before using that revision for
acceptance. Keep the checkout frozen during acceptance. The launcher
builds the Rust binary and copies the checkout's production frontend
build and views on each start.

1. Run `./trial start lamp`. Open the printed loopback URL. Expect a
   **Synthetic trial lamp** banner showing **Evening lighting** and
   **Sunset** above Controls. Open **Synthetic lighting comparison**.
   At **±5 min**, Sunset ranks first (84%) and Fixed time second (62%).
   Tap **±30 min** or press Tab then Right Arrow. Fixed time now ranks
   first (96%) and Sunset second (91%). Both improve, but Fixed time gains
   34 percentage points and Sunset gains only seven. Press Left Arrow
   or choose **±5 min** to restore the original ranking.
2. Stop with Ctrl+C. Run `./trial start lamp --model fixed` and look
   for **Fixed time** in the banner. Stop and run `./trial start lamp` again. The
   selection persists. The trial reuses its URL when the port is free.
   If the port is busy, it prints a new URL and remembers it for the
   next restart.
3. In another terminal run `./trial start comparison`. Expect **Sunset**
   there while **lamp** still shows **Fixed time**.
4. Stop **lamp** and run `./trial reset lamp`, then `./trial start lamp`.
   Expect **Sunset** with a fresh database and session. Check that
   **comparison** still works.
5. Stop both and run `./trial retire lamp` and `./trial retire comparison`
   to remove their data permanently.

Each trial owns its key, database, saved example and assets under
`storage/app/trials/<name>`. Keep this directory private. A stopped
trial is retained until retirement. Reset keeps the preferred port,
clears the trial data and restores the original example. Retirement
removes the port preference too. Use only synthetic examples.
The banner identifies the saved model. The comparison always shows both
models across all days using illustrative scores. Changing the window
affects only the open page. It does not save evidence or edit any trial.

## Experiment scenarios

Choose unused names. The first start saves the scenario. Later starts
can omit the option. A name already used for another scenario or the
lighting example stays with its original example. Use a different name
to keep both. The lighting banner's `--model` option applies only to
the lighting example.

1. Run `./trial start blank --scenario empty`. Open the printed URL.
   Expect **Create your first control**. Create **Test fan** and expect
   **Incomplete**. Stop with Ctrl+C and run `./trial start blank`.
   **Test fan** should still be there.
2. In another terminal run `./trial start sample --scenario populated`.
   Expect **Garden lights** to be ready with evidence and **Hall fan**
   to be incomplete. Select **Show archived controls** to reveal
   **Old lamp**. Open **Garden lights** and edit **Sunset**. Expect
   a corrections-only warning. Cancel and edit **Timer**. Expect no
   warning. Rename it **Clock**, save and stop the trial.
3. Run `./trial start sample` and reopen **Garden lights**. Expect
   **Clock**. Stop it, run `./trial reset sample` and restart it.
   Expect **Timer** again. Refresh **blank** and expect **Test fan**.
4. Stop **blank**, run `./trial reset blank` and restart it. Expect
   **Create your first control** again. **sample** still has its examples.
   Stop both before running `./trial retire blank` and
   `./trial retire sample` to discard both trials.

## Check discovery across a rename

Use a fresh local trial with synthetic names. Leave both terminals open.

1. In the first terminal run `./trial start garden --scenario populated`.
   Wait for the loopback URL and **Synthetic trial garden**.
2. In the same checkout in another terminal run `./trial discover garden`.
   Expect **Garden lights**, **Hall fan** and archived **Old lamp** with
   their identifiers. The Garden lights experiment lists **Sunset** and
   **Timer**, condition **All** and evaluation variant **Default**. Note
   the identifier beside **Timer**. Leave the command waiting.
3. Open the printed URL in the browser. Under **Garden lights**, choose
   **Edit model Timer**, change **Name** to **Clock** and choose
   **Save model**. Once **Clock** appears, press Enter in the second
   terminal. Expect `Clock <identifier> (unchanged)` with the same
   identifier you noted. Saving **clock** instead shows
   `clock <identifier> (unchanged)`. Only the browser makes changes.
4. To repeat, stop the server with Ctrl+C, run `./trial reset garden`
   and restart with `./trial start garden`. Reset discards this trial's
   edits and creates new identifiers on restart. To remove it instead,
   stop it and run `./trial retire garden`.

Discovery works only for a running local populated trial without
`--protected-origin`. The launcher generates a private credential for
each run. Its session file lives outside the checkout in Linux shared
memory under `/dev/shm/haa-trials-<uid>` (directory mode 0700, file mode
0600), scoped to the checkout and trial name. Normal shutdown removes it.
After a forced stop, the next start, reset or retirement clears stale
files. Discovery checks the server lock after connecting to guard against
port reuse. No credential entry or request logging is needed.
If authentication fails, restart the trial and rerun the command.
If you pressed Enter too soon, rerun before saving. If Timer is missing
or Clock already exists in any capitalization, use a fresh name for the trial or reset it.

## Rehearse evidence ingestion

Use two terminals in this checkout and an unused trial name. Like discovery,
the sender requires a running local populated trial without `--protected-origin`.
It discovers Garden lights, Sunset, All and Default by name. Leave these names
unchanged. The launcher handles authentication. Keep the trial directory private.

Each send uses a fresh key. Retry uses the pending key after an uncertain
outcome, otherwise the most recently accepted key. The sender saves those
keys and their target identifiers privately in the trial directory. Follow
the sender’s recovery command after an interruption. If submission did
not start, run `./trial send rehearsal` again. A retry at that point could
repeat an earlier accepted key. If the sender saved a pending key, a
retry was interrupted or the acceptance message failed to display, run
`./trial retry rehearsal` before sending again. **Duplicate** confirms
that the trial already accepted the contribution.

1. Run `./trial start rehearsal --scenario populated` and open the printed URL.
   Open **Garden lights** then **Evidence**. Sunset / All / Default starts
   with 60000 ms acceptable, 0 ms unacceptable and zero transitions.
   Choose **Active: Sunset**, **Active: All** and **Active: Default**.
2. In the second terminal run `./trial send rehearsal`. Expect **Accepted**.
   Choose **Refresh evidence**. Check that the three filters remain selected
   and the totals now read 90000 ms, 5000 ms, 2 to acceptable and 1 to
   unacceptable. Run `./trial retry rehearsal`. Expect **Duplicate**.
   Refresh again and check the totals are unchanged.
3. Choose **Back to control** and **Archive model Sunset**. Show archived
   models. Deletion is blocked. Run `./trial send rehearsal` again. Expect
   rejection of this fresh contribution because the combination is inactive.
   Open **Evidence** and check Sunset is archived and the totals are unchanged.
4. Select **Archived: Sunset**, **Active: All** and **Active: Default**.
   Choose **Reset** on that row. Review the four values and the delayed
   contribution warning. Coordinate pending submissions before a real reset.
   Choose **Confirm reset**. Check all three filters remain selected, then
   clear them and check there is no evidence. Return to the control and
   show archived models. Sunset should now allow deletion. Leave it archived.
5. Run `./trial retry rehearsal`. Expect **Duplicate** for the earlier
   accepted contribution. Reopen **Evidence** and check it remains empty.
   Stop with Ctrl+C and run `./trial start rehearsal`. Reopen the printed
   URL, check Sunset remains archived, retry again and refresh. Expect
   **Duplicate** and no evidence.
6. A row reset clears only the reviewed combination and retains accepted
   identifiers. To discard the whole rehearsal, stop the server, run
   `./trial reset rehearsal` and `./trial start rehearsal`. Sunset is active
   with the original 60000 ms and `./trial retry rehearsal` has nothing to
   retry. Stop and run `./trial retire rehearsal` to remove this trial.

## Inspect synthetic analytics evidence

Run `./trial start analytics --scenario analytics` with an unused trial
name. Open **Evening lighting** then **Evidence**. Select **Active: All**
in the condition filter. Use these four totals to check each score by hand.

| Model | Variant | Acceptable ms | Unacceptable ms | To acceptable | To unacceptable | Stationary |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Sunset | ±5 minutes | 84000 | 16000 | 1 | 1 | 84% |
| Fixed time | ±5 minutes | 62000 | 38000 | 1 | 1 | 62% |
| Sunset | ±30 minutes | 91000 | 9000 | 1 | 1 | 91% |
| Fixed time | ±30 minutes | 96000 | 4000 | 1 | 1 | 96% |

Multiply acceptable milliseconds by transitions to acceptable to get A.
Multiply unacceptable milliseconds by transitions to unacceptable to get B.
Stationary acceptability is A / (A + B) for these rankable rows. With one
transition each way the score equals the fraction of time acceptable.
Sunset leads at ±5 minutes and Fixed time leads at ±30 minutes.

Clear the condition filter to inspect the other rows. Each condition
stands alone. Do not add Weekday and Weekend to infer All.

- Both Weekend models tie at 50% under either window. At ±5 minutes,
  Fixed time / Weekday scores 70%, placing Fixed time / All third
  among active pairs. Filtering to All alone would put it second.
- Fixed time / Weekday has no ±30 minutes row. Sunset / Weekday has
  40000 ms acceptable and 10000 ms unacceptable at ±30 minutes but
  no transitions, so its evidence is insufficient. Neither Weekday
  pair qualifies for comparison.
- Select archived **Timer** for 80% under both windows on All.
  Clear that model filter and select archived **Exact** for Sunset's
  30% on All. Choose **Clear filters** so the Sunset / All / ±5 minutes
  row is visible again.

With the local trial running without `--protected-origin`, use another
terminal to run `./trial send analytics` once. Choose **Refresh evidence**.
Sunset / All / ±5 minutes now shows 114000 ms acceptable, 21000 ms
unacceptable, three transitions to acceptable and two to unacceptable.
The new stationary score is 342000 / (342000 + 42000) = 89.0625%.
The sender uses the same retry rules as the ingestion rehearsal above.

Stop with Ctrl+C and run `./trial start analytics`. The updated totals
persist. Stop again, run `./trial reset analytics` and restart with
`./trial start analytics` to recover the original inputs and clear the
retry key. Stop and run `./trial retire analytics` to remove the trial.

## Optional LAN access

Use a dedicated HTTPS origin on an operator-managed reverse proxy on the
same host. Require authentication before forwarding any request, disable
request logging and restrict access to the private network. Use a separate
hostname for each trial. The launcher cannot verify the proxy configuration.

Run `./trial start lamp --protected-origin https://lamp.example.invalid`
with your authenticated origin substituted. Forward to the printed loopback
URL, preserving the origin's Host header. Confirm unauthenticated requests
are denied before opening the HTTPS URL on the other device. The application
still binds only to loopback and marks cookies Secure. Disable the proxy
route before stopping the trial. Repeat the option and update the upstream
on each restart. Without this option the launcher uses local HTTP.

## Startup failures

The launcher reports the failed step, trial directory and a suggested
check on stderr. Key generation and migration each have a 30-second
timeout. The server has 15 seconds to respond to the readiness check.
The launcher discards child output, so no diagnostic log needs cleanup.
