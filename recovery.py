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


def verify(path):
    with closing(sqlite3.connect(f"file:{path}?mode=ro&immutable=1", uri=True)) as db:
        if not db.execute("SELECT 1 FROM sqlite_schema WHERE type='table' AND name='migrations'").fetchone():
            raise SystemExit("Missing migration history")
        if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise SystemExit("Database integrity check failed")


def snapshot(directory):
    copy = directory / LIVE.name
    with closing(sqlite3.connect(f"file:{LIVE}?mode=rw", uri=True)) as source:
        with closing(sqlite3.connect(copy)) as target:
            source.backup(target)
    verify(copy)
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
            archive = snapshot(Path(rollback))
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
