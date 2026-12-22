"""Exercise the recovery commands on disposable Compose projects only."""
import base64
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile
import time
import unittest
import uuid
import zipfile

ROOT = Path(__file__).resolve().parents[1]


class Recovery(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.archive = self.root / "snapshot.zip"
        self.project = "recovery" + uuid.uuid4().hex
        self.env = dict(os.environ, HAA_APP_KEY="base64:" + base64.b64encode(os.urandom(32)).decode())
        self.compose = ["docker", "compose", "-p", self.project, "--env-file", "/dev/null",
                        "-f", "compose.yaml"]
        self.addCleanup(self.command, *self.compose, "down", "-v", "--rmi", "local")
        self.command(*self.compose, "create", "--build", "app")
        self.command(*self.compose, "run", "--rm", "--no-deps", "-T", "app", "./app", "migrate", "--force")
        self.sql("CREATE TABLE synthetic (label TEXT)")
        self.sql("INSERT INTO synthetic VALUES ('sunset')")

    def command(self, *args, success=True):
        result = subprocess.run(args, cwd=ROOT, env=self.env, capture_output=True)
        self.assertEqual(result.returncode == 0, success, result.stderr[-500:])
        return result.stdout if success else result.stderr

    def sql(self, query):
        return self.command(
            "docker", "run", "--rm", "--network", "none", "--user", "10001:10001",
            "-v", self.project + "_data:/data", "python:3.13-slim-bookworm", "python", "-c",
            "import sqlite3, sys\nwith sqlite3.connect('/data/database.sqlite') as db:\n"
            "    print(db.execute(sys.argv[1]).fetchall())", query,
        )

    def test_verified_snapshot(self):
        self.command("./backup", self.project, self.archive)
        self.assertEqual(self.archive.stat().st_mode & 0o777, 0o600)
        with zipfile.ZipFile(self.archive) as archive:
            self.assertEqual(archive.namelist(), ["database.sqlite"])
            with sqlite3.connect(archive.extract("database.sqlite", self.root)) as db:
                self.assertEqual(db.execute("PRAGMA integrity_check").fetchall(), [("ok",)])
                self.assertEqual(db.execute("SELECT * FROM synthetic").fetchall(), [("sunset",)])
        self.command("./backup", self.project, self.archive, success=False)


    def test_restore_empty_volume(self):
        self.command("./backup", self.project, self.archive)
        self.command(*self.compose, "down", "-v")
        self.command(*self.compose, "create", "app")
        self.command("./restore", self.project, self.archive)
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('sunset',)]\n")


    def test_replacement(self):
        self.command("./backup", self.project, self.archive)
        self.sql("PRAGMA journal_mode=WAL")
        self.sql("UPDATE synthetic SET label='fixed'")
        self.command("./restore", self.project, self.archive, success=False)
        damaged = self.root / "damaged.zip"
        damaged.write_bytes(self.archive.read_bytes()[:-32])
        self.command("./restore", self.project, damaged, "--replace", success=False)
        with zipfile.ZipFile(damaged, "w") as archive:
            archive.writestr("database.sqlite", b"invalid database")
        self.command("./restore", self.project, damaged, "--replace", success=False)
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('fixed',)]\n")
        unrelated = self.root / "unrelated.sqlite"
        with sqlite3.connect(unrelated) as db:
            db.execute("CREATE TABLE other(value)")
        with zipfile.ZipFile(damaged, "w") as archive:
            archive.write(unrelated, "database.sqlite")
        self.command("./restore", self.project, damaged, "--replace", success=False)
        report = self.command("./restore", self.project, self.archive, "--replace")
        previous = Path(report.decode().split()[-1]).name
        self.command(*self.compose, "cp", f"app:/app/storage/app/{previous}", self.root)
        with zipfile.ZipFile(self.root / previous) as archive:
            with sqlite3.connect(archive.extract("database.sqlite", self.root)) as db:
                self.assertEqual(db.execute("SELECT * FROM synthetic").fetchall(), [("fixed",)])
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('sunset',)]\n")


    def test_running_application_excludes_maintenance(self):
        self.command("./backup", self.project, self.archive)
        self.sql("UPDATE synthetic SET label='fixed'")
        # Simulate slow migrations within the Compose startup grace period.
        container = self.command(*self.compose, "run", "-d", "--no-deps", "app",
                                 "sh", "-c", "sleep 16 && exec ./docker-entrypoint").strip().decode()
        self.addCleanup(self.command, "docker", "rm", "-f", container)
        # Allow the 30s start period, a regular 30s interval and the 5s probe timeout.
        deadline = time.monotonic() + 70
        while time.monotonic() < deadline:
            if self.command("docker", "inspect", "-f", "{{.State.Health.Status}}", container).strip() == b"healthy":
                break
            time.sleep(0.5)
        else:
            self.fail("Application failed to become healthy")
        busy = self.root / "busy.zip"
        for command in [("./backup", self.project, busy),
                        ("./restore", self.project, self.archive, "--replace")]:
            with self.subTest(command=command[0]):
                error = self.command(*command, success=False)
                self.assertIn(b"Stop the application and any maintenance first", error)
                self.assertFalse(busy.exists())
                self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('fixed',)]\n")


if __name__ == "__main__":
    unittest.main()
