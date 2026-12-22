from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile
from threading import Barrier
import unittest
from unittest.mock import patch

from application import build_artifact


def migrate(app, root):
    subprocess.run(
        [app, "migrate"], cwd=root, check=True,
        env=dict(APP_ENV="testing", DB_CONNECTION="sqlite",
                 DATABASE_URL="sqlite://test.sqlite?mode=rwc", OTEL_SDK_DISABLED="true"),
        timeout=15, capture_output=True,
    )


@contextmanager
def disposable_database(app, parent=None):
    with tempfile.TemporaryDirectory(dir=parent) as directory:
        root = Path(directory)
        migrate(app, root)
        yield root


def connect(root):
    return closing(sqlite3.connect(root / "test.sqlite", timeout=0))


def insert_user(db, name):
    db.execute("INSERT INTO users (name, email, password) VALUES (?, ?, '')",
               (name, "test@example.invalid"))


class SQLite(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = build_artifact()["executable"]

    def test_migrations_and_committed_records_survive_restart(self):
        with disposable_database(self.app) as root:
            with connect(root) as db:
                insert_user(db, "Test")
                db.commit()

            migrate(self.app, root)
            with connect(root) as db:
                self.assertEqual(db.execute("SELECT name FROM users").fetchall(), [("Test",)])

    def test_rollback_releases_write_lock_for_second_connection(self):
        with disposable_database(self.app) as root, connect(root) as first, connect(root) as second:
            insert_user(first, "First")
            self.assertEqual(second.execute("SELECT name FROM users").fetchall(), [])
            with self.assertRaisesRegex(sqlite3.OperationalError, "database is locked"):
                second.execute("BEGIN IMMEDIATE")
            first.rollback()
            second.execute("BEGIN IMMEDIATE")
            insert_user(second, "Second")
            second.commit()
            self.assertEqual(first.execute("SELECT name FROM users").fetchall(), [("Second",)])

    def test_parallel_cleanup_after_success_and_failure(self):
        ready = Barrier(2, timeout=30)

        def exercise(name):
            with disposable_database(self.app, workspace) as root, connect(root) as db:
                insert_user(db, name)
                db.commit()
                ready.wait()
                self.assertEqual(db.execute("SELECT name FROM users").fetchall(), [(name,)])
                if name == "Failure":
                    raise RuntimeError("synthetic failure")

        with tempfile.TemporaryDirectory() as directory:
            workspace = Path(directory)
            development = workspace / "development.sqlite"
            with closing(sqlite3.connect(development)) as db:
                db.execute("CREATE TABLE synthetic (id INTEGER)")
            before = development.read_bytes()
            with patch.dict(os.environ, DATABASE_URL=f"sqlite://{development}"):
                with ThreadPoolExecutor(max_workers=2) as workers:
                    success = workers.submit(exercise, "Success")
                    failure = workers.submit(exercise, "Failure")
                    success.result()
                    with self.assertRaisesRegex(RuntimeError, "synthetic failure"):
                        failure.result()
            self.assertEqual(list(workspace.iterdir()), [development])
            self.assertEqual(development.read_bytes(), before)
