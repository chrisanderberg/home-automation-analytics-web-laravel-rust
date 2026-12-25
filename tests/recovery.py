"""Exercise the recovery commands on disposable Compose projects only."""
import base64
from contextlib import closing, contextmanager
from http.client import HTTPConnection, HTTPException
import json
import os
from pathlib import Path
import runpy
import signal
import sqlite3
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch
import uuid
import zipfile

ROOT = Path(__file__).resolve().parents[1]
local_docker_environment = runpy.run_path(str(ROOT / "maintenance.py"))["local_docker_environment"]
defer_interrupts = runpy.run_path(str(ROOT / "setup"))["defer_interrupts"]


@contextmanager
def private_response():
    try:
        yield
    except (HTTPException, ValueError):
        raise AssertionError("Invalid deployment response") from None


def docker_environment():
    names = ("PATH", "HOME", "DOCKER_CONFIG", "DOCKER_HOST", "DOCKER_CONTEXT")
    env = {name: os.environ[name] for name in names if name in os.environ}
    env = local_docker_environment(env)
    env["HAA_APP_KEY"] = "base64:" + base64.b64encode(os.urandom(32)).decode()
    return env


class DockerConnection(unittest.TestCase):
    def test_local_socket_survives_application_reset(self):
        with tempfile.TemporaryDirectory() as directory, patch.dict(
            os.environ, DOCKER_CONFIG=directory, DOCKER_HOST="unix:///tmp/synthetic.sock",
            DOCKER_CONTEXT="default", HAA_APP_KEY="unrelated", COMPOSE_FILE="unrelated",
        ):
            env = docker_environment()
            self.assertEqual(env["DOCKER_HOST"], "unix:///tmp/synthetic.sock")
            self.assertIsNone(env.get("DOCKER_CONTEXT"))
            self.assertNotIn("COMPOSE_FILE", env)
            self.assertNotEqual(env["HAA_APP_KEY"], "unrelated")

    def test_context_switch_cannot_redirect_cleanup(self):
        with tempfile.TemporaryDirectory() as directory, patch.dict(
            os.environ, DOCKER_CONFIG=directory, DOCKER_HOST="", DOCKER_CONTEXT="",
        ):
            def docker(*args, env=None):
                return subprocess.run(["docker", "context", *args], env=env, check=True,
                                      capture_output=True, text=True, timeout=10).stdout.strip()

            docker("create", "local-test", "--docker", "host=unix:///tmp/synthetic.sock")
            docker("create", "remote-test", "--docker", "host=ssh://synthetic.invalid")
            docker("use", "local-test")
            env = docker_environment()
            docker("use", "remote-test")
            self.assertEqual(docker("inspect", "--format", "{{.Endpoints.docker.Host}}", env=env),
                             "unix:///tmp/synthetic.sock")

    def test_maintenance_keeps_inspected_daemon_after_context_switch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            docker = root / "docker"
            docker.write_text("""#!/usr/bin/env python3
import os
from pathlib import Path
import sys
import zipfile

config = Path(os.environ["DOCKER_CONFIG"])
context = config / "endpoint"
host = os.environ.get("DOCKER_HOST") or context.read_text()
if sys.argv[1:3] == ["context", "inspect"]:
    print(host)
elif sys.argv[1:3] == ["volume", "inspect"]:
    assert host == "unix:///initial.sock"
    context.write_text("unix:///different.sock")
    print("synthetic")
elif sys.argv[1] == "run":
    (config / "used").write_text(host)
    if "backup" in sys.argv:
        with zipfile.ZipFile(sys.stdout.buffer, "w") as archive:
            archive.writestr("database.sqlite", b"synthetic")
else:
    sys.exit(1)
""")
            docker.chmod(0o700)
            env = dict(os.environ, DOCKER_CONFIG=directory, DOCKER_HOST="", DOCKER_CONTEXT="",
                       PATH=directory + os.pathsep + os.environ["PATH"])
            archive = root / "snapshot.zip"
            for command in (["./backup", "synthetic", archive], ["./restore", "synthetic", archive, "--replace"]):
                with self.subTest(command=command[0]):
                    (root / "endpoint").write_text("unix:///initial.sock")
                    (root / "used").unlink(missing_ok=True)
                    subprocess.run(command, cwd=ROOT, env=env, check=True, capture_output=True, timeout=10)
                    self.assertEqual((root / "used").read_text(), "unix:///initial.sock")

            (root / "endpoint").write_text("ssh://synthetic.invalid")
            result = subprocess.run(["./restore", "synthetic", archive, "--replace"],
                                    cwd=ROOT, env=env, capture_output=True, text=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("local Unix socket", result.stderr)

    def test_remote_context_refused_before_project_creation(self):
        with tempfile.TemporaryDirectory() as directory, patch.dict(
            os.environ, DOCKER_CONFIG=directory, DOCKER_HOST="", DOCKER_CONTEXT="",
        ):
            subprocess.run(["docker", "context", "create", "synthetic", "--docker",
                            "host=ssh://synthetic.invalid"], check=True, capture_output=True)
            os.environ["DOCKER_CONTEXT"] = "synthetic"
            with self.assertRaisesRegex(RuntimeError, "local"):
                docker_environment()


class InterruptibleTest(unittest.TestCase):
    @defer_interrupts()
    def doCleanups(self):
        return super().doCleanups()

    def run(self, result=None):
        try:
            return super().run(result)
        except KeyboardInterrupt:
            # unittest skips registered cleanups on KeyboardInterrupt.
            self.doCleanups()
            raise


class Installation(InterruptibleTest):
    def assert_evidence_totals(self, row, copies):
        fields = ("acceptableMs", "unacceptableMs", "toAcceptable", "toUnacceptable")
        totals = [row[field] for field in fields]
        expected = [str(value * copies) for value in self._increments]
        self.assertTrue(totals == expected, "Evidence totals changed")

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.archive = self.root / "snapshot.zip"
        self.project = "recovery" + uuid.uuid4().hex
        self.env = docker_environment()
        self.compose = ["docker", "compose", "-p", self.project, "--env-file", "/dev/null",
                        "-f", "compose.yaml"]
        self.addCleanup(self.cleanup_command, *self.compose, "down", "-v", "--rmi", "local")

    def cleanup_command(self, *args):
        try:
            self.command(*args, isolated=True)
        except self.failureException:
            # Compose may itself have been interrupted during a partial teardown.
            self.command(*args, isolated=True)

    def command(self, *args, success=True, isolated=False):
        action = args[1] if args[0] == "docker" else args[0]
        if action == "compose":
            index = 2
            while args[index] in ("-p", "--env-file", "-f"):
                index += 2
            action = f"compose {args[index]}"
        timeout = 1800 if action == "compose build" or "--build" in args else 120
        try:
            result = subprocess.run(args, cwd=ROOT, env=self.env, capture_output=True,
                                    timeout=timeout, start_new_session=isolated)
        except subprocess.TimeoutExpired:
            self.fail(f"Timeout after {timeout}s from {action}")
        if (result.returncode == 0) != success:
            self.fail(f"Unexpected exit {result.returncode} from {action}")
        return result.stdout if success else result.stderr

    def volume_python(self, script, *args):
        return self.command(
            "docker", "run", "--rm", "--network", "none", "--user", "10001:10001",
            "-v", self.project + "_data:/data", "python:3.13-slim-bookworm", "python", "-c",
            script, *args,
        )

    def sql(self, query):
        return self.volume_python(
            "import sqlite3, sys\nwith sqlite3.connect('/data/database.sqlite') as db:\n"
            "    print(db.execute(sys.argv[1]).fetchall())", query,
        )


class Recovery(Installation):
    _increments = (1200, 3400, 5, 7)

    def setUp(self):
        super().setUp()
        self.command(*self.compose, "create", "--build", "app")
        self.command(*self.compose, "run", "--rm", "--no-deps", "-T", "app", "./app", "migrate", "--force")
        self.sql("CREATE TABLE synthetic (label TEXT)")
        self.sql("INSERT INTO synthetic VALUES ('sunset')")

    def test_verified_snapshot(self):
        self.command("./backup", self.project, self.archive)
        self.assertEqual(self.archive.stat().st_mode & 0o777, 0o600)
        with zipfile.ZipFile(self.archive) as archive:
            self.assertEqual(archive.namelist(), ["database.sqlite"])
            with sqlite3.connect(archive.extract("database.sqlite", self.root)) as db:
                self.assertEqual(db.execute("PRAGMA integrity_check").fetchall(), [("ok",)])
                self.assertEqual(db.execute("SELECT * FROM synthetic").fetchall(), [("sunset",)])
        before = self.archive.read_bytes()
        self.sql("UPDATE synthetic SET label='changed'")
        self.command("./backup", self.project, self.archive, success=False)
        self.assertEqual(self.archive.read_bytes(), before)


    def wait_for_healthy(self, container):
        # Allow the 30s start period, a regular 30s interval and the 5s probe timeout.
        deadline = time.monotonic() + 70
        while time.monotonic() < deadline:
            if self.command("docker", "inspect", "-f", "{{.State.Health.Status}}", container).strip() == b"healthy":
                break
            time.sleep(0.5)
        else:
            self.fail("Application failed to become healthy")

    def start_app(self):
        with defer_interrupts():
            container = self.command(*self.compose, "run", "-d", "--no-deps", "-p", "127.0.0.1::8000",
                                     "app", isolated=True).strip().decode()
            self.addCleanup(self.cleanup_command, "docker", "rm", "-f", container)
        self.wait_for_healthy(container)
        port = int(self.command("docker", "port", container, "8000/tcp").split(b":")[-1])
        return container, port

    def create_combination(self):
        control, model, condition, variant = (str(uuid.uuid4()) for _ in range(4))
        definitions = (("strategy_models", model), ("conditions", condition), ("evaluation_variants", variant))
        self.sql(f"INSERT INTO controls(id, name, name_key) VALUES ('{control}', 'Gate', 'gate')")
        for table, identifier in definitions:
            self.sql(f"INSERT INTO {table}(id, control_id, name, name_key) "
                     f"VALUES ('{identifier}', '{control}', 'Example', 'example')")
        return control, model, condition, variant

    def test_restore_evidence_and_duplicate_protection_together(self):
        control, model, condition, variant = self.create_combination()
        self.env["ANALYTICS_API_TOKEN"] = uuid.uuid4().hex
        before, after = str(uuid.uuid4()), str(uuid.uuid4())
        path = f"/controls/{control}"

        def submit(key, status):
            headers = {"Authorization": "Bearer " + self.env["ANALYTICS_API_TOKEN"],
                       "Content-Type": "application/json", "Idempotency-Key": key}
            body = {"control_id": control, "model_id": model, "condition_id": condition,
                    "variant_id": variant, "acceptable_ms": 1200, "unacceptable_ms": 3400,
                    "to_acceptable": 5, "to_unacceptable": 7}
            with private_response(), closing(HTTPConnection("127.0.0.1", port, timeout=5)) as client:
                client.request("POST", "/api/v1/evidence", json.dumps(body), headers)
                response = client.getresponse()
                self.assertEqual(response.status, status)
                receipt = response.read()
                if status == 204:
                    self.assertTrue(not receipt, "Expected an empty acknowledgment")
                else:
                    self.assertTrue(json.loads(receipt) == {"error": "duplicate_contribution"})

        inertia_headers = {"X-Inertia": "true"}

        def check_totals(copies):
            with private_response(), closing(HTTPConnection("127.0.0.1", port, timeout=5)) as client:
                client.request("GET", path + "/evidence", headers=inertia_headers)
                response = client.getresponse()
                if response.status == 409 and response.getheader("X-Inertia-Version"):
                    inertia_headers["X-Inertia-Version"] = response.getheader("X-Inertia-Version")
                    response.read()
                    client.request("GET", path + "/evidence", headers=inertia_headers)
                    response = client.getresponse()
                self.assertEqual(response.status, 200)
                row, = json.loads(response.read())["props"]["rows"]
                self.assert_evidence_totals(row, copies)

        container, port = self.start_app()
        submit(before, 204)
        self.command("docker", "stop", container)
        self.command("./backup", self.project, self.archive)

        container, port = self.start_app()
        submit(after, 204)
        check_totals(copies=2)
        self.command("docker", "stop", container)
        self.command("./restore", self.project, self.archive, "--replace")

        _, port = self.start_app()
        check_totals(copies=1)
        for group, identifier in (("models", model), ("conditions", condition), ("variants", variant)):
            with private_response(), closing(HTTPConnection("127.0.0.1", port, timeout=5)) as client:
                client.request("DELETE", f"{path}/{group}/{identifier}",
                               json.dumps({"id": identifier, "confirmed": True, "revision": 1}),
                               {"Content-Type": "application/json", "Accept": "application/json",
                                "Sec-Fetch-Site": "same-origin"})
                response = client.getresponse()
                self.assertEqual(response.status, 422)
                errors = json.loads(response.read())["errors"]
                self.assertTrue("confirmed" in errors, "Missing deletion confirmation error")
        submit(before, 409)
        check_totals(copies=1)
        submit(after, 204)
        check_totals(copies=2)

    def test_edits_and_archival_preserve_combination_totals(self):
        control, model, condition, variant = self.create_combination()
        definitions = (("strategy_models", model), ("conditions", condition), ("evaluation_variants", variant))
        self.sql("INSERT INTO combination_totals(control_id, model_id, condition_id, variant_id, "
                 "acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable) "
                 f"VALUES ('{control}', '{model}', '{condition}', '{variant}', 1200, 3400, 5, 7)")

        def check_snapshot(stage, control_name, definition_name, archived):
            snapshot = self.root / f"{stage}.zip"
            self.command("./backup", self.project, snapshot)
            with zipfile.ZipFile(snapshot) as archive:
                database = archive.extract("database.sqlite", self.root / stage)
                with closing(sqlite3.connect(database)) as db:
                    self.assertEqual(db.execute("PRAGMA integrity_check").fetchall(), [("ok",)])
                    self.assertEqual(db.execute("SELECT id, name, archived FROM controls").fetchall(),
                                     [(control, control_name, archived)])
                    for table, identifier in definitions:
                        self.assertEqual(db.execute(f"SELECT id, control_id, name, archived FROM {table}").fetchall(),
                                         [(identifier, control, definition_name, archived)])
                    self.assertEqual(db.execute(
                        "SELECT control_id, model_id, condition_id, variant_id, acceptable_ms, "
                        "unacceptable_ms, to_acceptable, to_unacceptable FROM combination_totals"
                    ).fetchall(), [(control, model, condition, variant, 1200, 3400, 5, 7)])

        check_snapshot("before", "Gate", "Example", 0)
        container, port = self.start_app()
        path = f"/controls/{control}"
        for target in (path, f"{path}/models/{model}", f"{path}/conditions/{condition}", f"{path}/variants/{variant}"):
            for suffix, body in (("/archive", {}), ("", {"name": "Corrected", "revision": 2})):
                client = HTTPConnection("127.0.0.1", port, timeout=5)
                try:
                    client.request("PUT", target + suffix, json.dumps(body),
                                   {"Content-Type": "application/json", "Accept": "application/json",
                                    "Sec-Fetch-Site": "same-origin"})
                    self.assertEqual(client.getresponse().status, 302)
                finally:
                    client.close()
        self.command("docker", "stop", container)
        check_snapshot("after", "Corrected", "Corrected", 1)

    def test_backup_rejects_missing_control_tables(self):
        self.sql("DROP TABLE conditions")
        self.command("./backup", self.project, self.archive, success=False)
        self.assertFalse(self.archive.exists())

    def test_backup_rejects_missing_models(self):
        self.sql("DROP TABLE strategy_models")
        self.command("./backup", self.project, self.archive, success=False)
        self.assertFalse(self.archive.exists())

    def test_backup_rejects_missing_contribution_registry(self):
        self.sql("DROP TABLE accepted_contributions")
        self.command("./backup", self.project, self.archive, success=False)
        self.assertFalse(self.archive.exists())

    def test_backup_rejects_missing_totals(self):
        self.sql("DROP TABLE combination_totals")
        self.command("./backup", self.project, self.archive, success=False)
        self.assertFalse(self.archive.exists())

    def revert_to_before_totals(self):
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000011_add_evidence_freshness'")
        self.sql("DROP TABLE accepted_contributions")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000010_register_contributions'")
        self.sql("DROP TABLE combination_totals")
        for table in ("strategy_models", "conditions", "evaluation_variants"):
            self.sql(f"DROP INDEX {table}_owner")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000009_create_combination_totals'")

    def test_upgrade_suspended_experiment_and_restore_definition_states(self):
        self.revert_to_before_totals()
        # Reproduce the feature base before definitions had individual archive states.
        tables = ("strategy_models", "conditions", "evaluation_variants")
        control = str(uuid.uuid4())
        self.sql(f"INSERT INTO controls(id, name, name_key, archived) VALUES ('{control}', 'Gate', 'gate', 1)")
        definitions = {table: str(uuid.uuid4()) for table in tables}
        for table, identifier in definitions.items():
            self.sql(f"ALTER TABLE {table} DROP COLUMN archived")
            self.sql(f"INSERT INTO {table}(id, control_id, name, name_key) "
                     f"VALUES ('{identifier}', '{control}', 'Example', 'example')")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000008_add_definition_archive_state'")
        self.command("./backup", self.project, self.archive)
        self.command(*self.compose, "down", "-v")
        self.command(*self.compose, "create", "app")
        self.command("./restore", self.project, self.archive)
        self.command(*self.compose, "run", "--rm", "--no-deps", "-T", "app", "./app", "migrate", "--force")
        self.assertEqual(self.sql(f"SELECT archived FROM controls WHERE id='{control}'"), b"[(1,)]\n")
        for table, identifier in definitions.items():
            self.assertEqual(self.sql(f"SELECT archived FROM {table} WHERE id='{identifier}' "
                                      f"AND control_id='{control}'"), b"[(0,)]\n")
        self.sql("UPDATE conditions SET archived=1")
        upgraded = self.root / "upgraded.zip"
        self.command("./backup", self.project, upgraded)
        self.sql("UPDATE conditions SET archived=0")
        self.command("./restore", self.project, upgraded, "--replace")
        self.assertEqual(self.sql("SELECT archived FROM conditions"), b"[(1,)]\n")
        self.assertEqual(self.sql("SELECT archived FROM strategy_models"), b"[(0,)]\n")

    def test_restore_earlier_migration_history(self):
        self.revert_to_before_totals()
        for table in ("strategy_models", "evaluation_variants", "conditions", "controls",
                      "job_batch_jobs", "job_batches", "failed_jobs", "jobs"):
            self.sql(f"DROP TABLE {table}")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000001_manage_definitions'")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000008_add_definition_archive_state'")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000006_add_control_archive_state'")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000007_add_metadata_revisions'")
        self.sql("DELETE FROM migrations WHERE migration='2026_12_24_000000_create_controls'")
        self.sql("DELETE FROM migrations WHERE migration='0001_01_01_000003_create_jobs_table'")
        self.command("./backup", self.project, self.archive)
        self.command(*self.compose, "down", "-v")
        self.command(*self.compose, "create", "app")
        self.command("./restore", self.project, self.archive)
        self.command(*self.compose, "run", "--rm", "--no-deps", "-T", "app", "./app", "migrate", "--force")
        self.assertEqual(self.sql("SELECT COUNT(*) FROM controls"), b"[(0,)]\n")
        self.assertEqual(self.sql("SELECT COUNT(*) FROM jobs"), b"[(0,)]\n")
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('sunset',)]\n")

    def test_restore_empty_volume(self):
        self.command("./backup", self.project, self.archive)
        self.command(*self.compose, "down", "-v")
        self.command(*self.compose, "create", "app")
        self.command("./restore", self.project, self.archive)
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('sunset',)]\n")


    def test_replacement(self):
        self.command("./backup", self.project, self.archive)
        self.sql("PRAGMA journal_mode=WAL")
        self.sql("UPDATE synthetic SET label='intermediate'")
        # An older release may need to roll back after a newer migration ran.
        self.sql("INSERT INTO migrations (migration, batch) VALUES ('future_migration', 2)")
        self.command("./restore", self.project, self.archive, success=False)
        damaged = self.root / "damaged.zip"
        damaged.write_bytes(self.archive.read_bytes()[:-32])
        self.command("./restore", self.project, damaged, "--replace", success=False)
        with zipfile.ZipFile(damaged, "w") as archive:
            archive.writestr("database.sqlite", b"invalid database")
        self.command("./restore", self.project, damaged, "--replace", success=False)
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('intermediate',)]\n")
        unrelated = self.root / "unrelated.sqlite"
        with sqlite3.connect(unrelated) as db:
            db.execute("CREATE TABLE other(value)")
            db.execute("CREATE TABLE migrations(id INTEGER PRIMARY KEY, migration TEXT, batch INTEGER)")
            db.execute("INSERT INTO migrations VALUES (1, 'other_application', 1)")
        with zipfile.ZipFile(damaged, "w") as archive:
            archive.write(unrelated, "database.sqlite")
        self.command("./restore", self.project, damaged, "--replace", success=False)
        # Simulate a stopped writer without a clean close or final checkpoint.
        self.volume_python("""
import os, sqlite3
db = sqlite3.connect("/data/database.sqlite")
db.execute("UPDATE synthetic SET label='fixed'")
db.commit()
os._exit(0)
""")
        self.volume_python("""
from pathlib import Path
import sqlite3
assert Path("/data/database.sqlite-wal").stat().st_size > 32
db = sqlite3.connect("file:/data/database.sqlite?immutable=1", uri=True)
assert db.execute("SELECT * FROM synthetic").fetchall() == [("intermediate",)]
""")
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
        with defer_interrupts():
            container = self.command(*self.compose, "run", "-d", "--no-deps", "app",
                                     "sh", "-c", "sleep 16 && exec ./docker-entrypoint", isolated=True).strip().decode()
            self.addCleanup(self.cleanup_command, "docker", "rm", "-f", container)
        self.wait_for_healthy(container)
        busy = self.root / "busy.zip"
        for command in [("./backup", self.project, busy),
                        ("./restore", self.project, self.archive, "--replace")]:
            with self.subTest(command=command[0]):
                error = self.command(*command, success=False)
                self.assertIn(b"Stop the application and any maintenance first", error)
                self.assertFalse(busy.exists())
                self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('fixed',)]\n")


def run_suite(name):
    for signum in (signal.SIGINT, signal.SIGHUP, signal.SIGTERM):
        signal.signal(signum, signal.default_int_handler)
    try:
        unittest.main()
    except KeyboardInterrupt:
        raise SystemExit(f"{name} tests interrupted")


if __name__ == "__main__":
    run_suite("Recovery")
