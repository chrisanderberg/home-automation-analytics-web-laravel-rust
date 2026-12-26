# Synthetic operator trials

Run `./setup --parallel` in a dedicated Linux checkout of the candidate.
Run `./verify full` and finish review before using that revision for
acceptance. Keep the checkout frozen during acceptance. The launcher
builds the Rust binary and copies the checkout's production frontend
build and views on each start.

Use the [analytics walkthrough](#analytics-walkthrough) for combined acceptance.
Choose an unused name. A plain `./trial start lamp` starts an empty collection.
The banner identifies the trial and its scenario. Each name has a private key,
database and assets under `storage/app/trials/<name>`. Keep that directory
private and use synthetic data only. Stop with Ctrl+C. Restarting keeps the
scenario and changes and reuses the URL when the port is free. If busy, the
launcher remembers a new port. Reset clears the trial data and keeps its
scenario and preferred port. Retirement removes both. Use a different name
to run another scenario alongside it.

## Experiment scenarios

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
this rehearsal requires a running local populated trial without `--protected-origin`.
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
3. Choose **Experiment** and **Archive model Sunset**. Show archived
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

## Analytics walkthrough

Run `./trial start analytics --scenario analytics` with an unused trial
name on local loopback without `--protected-origin`. Open the printed URL,
check the **Synthetic trial analytics** banner and open **Evening lighting** then **Evidence**. Select **Active: All**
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

1. Open **Rankings** and explicitly select **±5 minutes**. Inspect
   **Sunset / All** at rank 1 and reconcile the durations and transitions
   with the table above. Fixed time / Weekday scores 70%, so Fixed time /
   All ranks third. Both Weekend pairs tie at 50% and share a badge color.
   Check that sorting the list preserves their color. Return to the matrix.
   Conditions can overlap.
2. Switch to **±30 minutes**. Fixed time / All leads at 96% and Sunset /
   All follows at 91%. Fixed time / Weekday has no evidence. Inspect
   Sunset / Weekday to see why 40000 ms acceptable and 10000 ms
   unacceptable with no transitions give insufficient evidence.
3. Return to **±5 minutes**. Deselect Weekday and watch Fixed time / All
   rise to second. Check the colors update with the eligible population
   from green through yellow to red. Unranked pairs stay neutral.
   Select Weekday again, deselect Weekend and include **Timer (Archived)**.
   Timer / All ranks second at 80%.
4. Follow **Compare**. Check the baseline is ±5 minutes and the alternative
   is ±30 minutes. Of six selected pairs, only the three All pairs can be
   compared. Expand **Excluded pairs** to check the Weekday reasons,
   including Timer with no evidence on either side.
5. Expect pair counts **↑ 1 · ↓ 2 · → 0**. In **Slope chart**, hover over
   or tab to Fixed time / All on the left (62%, rank 3). Follow the thicker
   black line to the highlighted result on the right (96%, rank 1, **↑ 2**).
   Other lines fade. Click, tap or press Enter to pin the pair. Move away,
   then select Timer (Archived) / All to switch the highlight. Select either
   highlighted end again or press Escape to clear it. On a narrow screen,
   scroll the chart horizontally if needed.
   Check **Table** for the same ranks and a gain of 34 percentage points.
   Sunset moves from 1 to 2 despite improving by seven points. Timer falls
   from 2 to 3. Return to **Slope chart**, choose **Swap** and trace Fixed
   time / All from the right back to the left. Verify the reversed scores
   and ranks in **Table**. Fixed time now shows **↓ 2** and Sunset **↑ 1**.
6. Keep Weekend excluded. Choose **Download full control CSV**. Keep the
   original file unchanged. In another terminal in this checkout run
   `./trial check-export analytics < "/path/to/download.csv"` using the
   downloaded path. Expect **CSV matches the authenticated export.** This
   uses the running trial's local credential and compares bytes in memory.
   Leave the data unchanged between downloads. Never print or copy the token.
   Import text columns as text to avoid spreadsheet formula interpretation.
   Expect 27 data rows (3 models × 3 conditions × 3 variants), including
   Weekend, archived Timer and Exact, and four zeros for Timer / Weekend /
   Exact. Sunset / All / Exact has 30000 and 70000 ms.
7. Leave Compare open and run `./trial send analytics` once. The displayed
   scores and generation time stay fixed. The old download now fails the
   same check. Choose **Refresh report**. Sunset / All at ±5 minutes changes
   from 84% to 89.06%. Inspect its 114000 ms acceptable, 21000 ms unacceptable,
   three transitions to acceptable and two to unacceptable. The score is
   342000 / (342000 + 42000) = 89.0625%. Use the retry rules above if interrupted.

Stop with Ctrl+C and run `./trial start analytics`. The updated totals
persist. Stop again, run `./trial reset analytics` and restart with
`./trial start analytics` to clear the retry key. Reopen Rankings and
select ±5 minutes to confirm Sunset leads again at 84%. Stop and run `./trial retire analytics` to remove the trial.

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
