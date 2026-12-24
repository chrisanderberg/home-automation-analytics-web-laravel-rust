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
