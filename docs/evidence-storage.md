# Plan storage for evidence

Count each new contribution accepted for one control, model, condition and
evaluation variant. If a sender reports separately for All and two overlapping
conditions, count three contributions per model and variant each time.
Retries with the same key and rejected submissions add no new keys.

The application adds increments to running totals and discards each payload.
It keeps accepted identifiers permanently so an old retry cannot add evidence
again. Archiving, resetting evidence and deleting definitions leave these keys
in place. Budget for the installation's lifetime, including retired combinations.

## Estimated annual growth

For a first estimate, allow **50 bytes per accepted key**, rounded up from
the observations below. Multiply by the number of reporting combinations,
reports per combination per day and 365. Sum groups with different schedules.
Add this growth to your current database size.

| Reporting interval | Keys per combination per year | 1 combination | 10 combinations | 100 combinations |
| --- | ---: | ---: | ---: | ---: |
| Hourly | 8,760 | 0.42 MiB | 4.18 MiB | 41.77 MiB |
| Every 15 minutes | 35,040 | 1.67 MiB | 16.71 MiB | 167.08 MiB |
| Every minute | 525,600 | 25.06 MiB | 250.63 MiB | 2,506.26 MiB |

These projections assume continuous reporting, one new key per interval and
1 MiB = 1,048,576 bytes. Actual growth can be higher. The test holds the
combination fixed, so it cannot measure the cost of adding definitions and
totals for many combinations. Sessions, schema changes and different SQLite
settings can also change storage needs. Monitor free space and compare
successive uncompressed backup sizes against the projection.

## Reproduce the measurement

From a development checkout with Docker Compose v2, run the following after
[setup](../README.md#local-development).

```sh
python3 -B tests/deployment.py Deployment.test_evidence_storage_growth
```

This Docker verification test runs the native build on loopback with the
Compose configuration, production entrypoint and a disposable database.
It needs no Docker daemon, installation data or supplied credential. It creates
one synthetic control and model, then discovers the combination with All and
Default. The baseline includes migrations and these definitions. The test
sends one authenticated request per fresh random UUIDv4 to the same combination
and counts only empty HTTP 204 responses.

At each cumulative count, the test uses SQLite's backup API to copy committed
state, including changes still in the write-ahead log. It measures the closed,
uncompressed snapshot in bytes. Growth includes the first totals row and
database indexes. SQLite allocates whole pages and can reuse free space.
Random insertion order changes how full pages are, so expect different results
between runs and uneven growth between samples.

## Observed growth

Two fresh runs with the application at `eee610e` used 4,096-byte SQLite pages. All sizes
below are bytes. Growth is relative to each run's zero-key snapshot.

| Accepted keys | Run 1 size | Run 1 growth | Run 2 size | Run 2 growth |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 184,320 | 0 | 184,320 | 0 |
| 1,000 | 233,472 | 49,152 | 229,376 | 45,056 |
| 5,000 | 413,696 | 229,376 | 417,792 | 233,472 |
| 10,000 | 647,168 | 462,848 | 651,264 | 466,944 |

Dividing the final growth by 10,000 gives about **46.3 and 46.7 bytes per
accepted key** for this workload.

## Backups and recovery

Allow extra space for journals, temporary files, several full database copies
during maintenance and each retained backup. Compression varies. Follow the
[backup procedure](../README.md#back-up-before-upgrading) and restore totals,
freshness and the identifier registry together. Pause senders during recovery.
An older snapshot loses later acknowledgments and their keys. Discarded
contributions may be unrecoverable and retries of missing keys can count again.
Coordinate pending work with senders before resuming.
