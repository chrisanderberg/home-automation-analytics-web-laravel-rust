"""Runs inside an isolated maintenance container."""
import fcntl
import os
from pathlib import Path
import shutil
import sqlite3
import sys
import tempfile
import zipfile
from contextlib import closing

DATA = Path("/data")
LIVE = DATA / "database.sqlite"


def verify(path, *, rollback=False):
    with closing(sqlite3.connect(f"file:{path}?mode=ro&immutable=1", uri=True)) as db:
        tables = {name for name, in db.execute("SELECT name FROM sqlite_schema WHERE type='table'")}
        if "migrations" not in tables:
            raise SystemExit("Missing migration history")
        history = [name for name, in db.execute("SELECT migration FROM migrations ORDER BY id")]
        known = sys.argv[2:]
        # An older release must preserve newer data before rolling an upgrade back.
        if rollback and len(history) > len(known):
            history = history[:len(known)]
        if not history or history != known[:len(history)]:
            raise SystemExit("Incompatible migration history")
        baseline = {
            "0001_01_01_000000_create_users_table": {"users"},
            "0001_01_01_000001_create_sessions_table": {"sessions"},
            "0001_01_01_000002_create_cache_table": {"cache", "cache_locks"},
            "0001_01_01_000003_create_jobs_table": {"jobs", "failed_jobs", "job_batches", "job_batch_jobs"},
            "2026_12_24_000000_create_controls": {"controls", "conditions", "evaluation_variants"},
            "2026_12_24_000001_manage_definitions": {"strategy_models"},
            "2026_12_24_000009_create_combination_totals": {"combination_totals"},
            "2026_12_24_000010_register_contributions": {"accepted_contributions"},
        }
        if any(not baseline.get(name, set()) <= tables for name in history):
            raise SystemExit("Missing application tables")
        if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise SystemExit("Database integrity check failed")


def snapshot(directory, *, rollback=False):
    copy = directory / LIVE.name
    with closing(sqlite3.connect(f"file:{LIVE}?mode=rw", uri=True)) as source:
        with closing(sqlite3.connect(copy)) as target:
            source.backup(target)
    verify(copy, rollback=rollback)
    archive = directory / "snapshot.zip"
    with zipfile.ZipFile(archive, "x") as output:
        output.write(copy, LIVE.name)
    return archive


def restore(directory):
    with tempfile.TemporaryFile() as stream:
        shutil.copyfileobj(sys.stdin.buffer, stream)
        with zipfile.ZipFile(stream) as archive:
            if archive.namelist() != [LIVE.name]:
                raise SystemExit("Unexpected archive contents")
            candidate = Path(archive.extract(LIVE.name, directory))
    verify(candidate)
    if LIVE.exists():
        if sys.argv[1] != "replace":
            raise SystemExit("Database already exists. Confirm replacement with --replace")
        with tempfile.TemporaryDirectory(dir=DATA) as rollback:
            archive = snapshot(Path(rollback), rollback=True)
            previous = DATA / f"previous-{Path(rollback).name}.zip"
            with zipfile.ZipFile(archive) as check:
                if check.testzip():
                    raise SystemExit("Rollback verification failed")
            os.link(archive, previous)
            with previous.open("rb") as file:
                os.fsync(file.fileno())
            os.fsync(lock)
            print(f"Previous snapshot retained at {previous}", flush=True)
    if any(DATA.glob("database.sqlite-*")):
        raise SystemExit("Unexpected SQLite sidecar files. Restore into a fresh volume instead")
    with candidate.open("rb") as file:
        os.fsync(file.fileno())
    candidate.replace(LIVE)
    os.fsync(lock)


os.umask(0o077)
lock = os.open(DATA, os.O_RDONLY)
try:
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
except BlockingIOError:
    raise SystemExit("Stop the application and any maintenance first")
if sys.argv[1] == "backup":
    with tempfile.TemporaryDirectory() as temporary:
        with snapshot(Path(temporary)).open("rb") as source:
            shutil.copyfileobj(source, sys.stdout.buffer)
else:
    with tempfile.TemporaryDirectory(dir=DATA) as temporary:
        restore(Path(temporary))
