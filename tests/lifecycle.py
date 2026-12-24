"""Rehearse an upgrade in a private, disposable deployment."""
from contextlib import contextmanager, suppress
from http.client import HTTPConnection
from io import StringIO
import json
import os
from pathlib import Path
import secrets
import shutil
import signal
import socket
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch

from recovery import Installation, ROOT, defer_interrupts, docker_environment, run_suite


def check_private(output, markers):
    if any(marker in output for marker in markers):
        raise AssertionError("Disclosure in deployment diagnostics")


@contextmanager
def browser_session(address, output=None):
    command = ["./verify", "focused", "browser", "welcome", "--url", f"http://{address}"]
    browser = None
    try:
        with defer_interrupts():
            browser = subprocess.Popen(command, cwd=ROOT, start_new_session=True,
                                       stdout=output, stderr=output)
        yield browser
    finally:
        if browser is not None:
            with defer_interrupts():
                if browser.poll() is None:
                    # Give Playwright time to close its detached Chromium process.
                    with suppress(ProcessLookupError):
                        os.killpg(browser.pid, signal.SIGTERM)
                        time.sleep(1)
                        os.killpg(browser.pid, signal.SIGKILL)
                    browser.wait()


def run_browser(address):
    with browser_session(address) as browser:
        status = browser.wait(timeout=60)
    if status:
        raise subprocess.CalledProcessError(status, browser.args)


class BrowserTimeout(unittest.TestCase):
    def test_timeout_closes_stalled_chromium_connection(self):
        with socket.socket() as server:
            server.bind(("127.0.0.1", 0))
            server.listen()

            address = f"127.0.0.1:{server.getsockname()[1]}"
            with self.assertRaises(subprocess.TimeoutExpired), browser_session(
                address, output=subprocess.DEVNULL
            ) as browser:
                deadline = time.monotonic() + 30
                server.settimeout(30)
                connection, _ = server.accept()
                self.addCleanup(connection.close)
                connection.settimeout(max(0, deadline - time.monotonic()))
                self.assertTrue(connection.recv(4096))
                browser.wait(timeout=1)

            connection.settimeout(2)
            while connection.recv(4096):
                pass


class Privacy(unittest.TestCase):
    def test_build_context_only_includes_application_inputs(self):
        expected = {
            "resources/views/app.html", "resources/css/app.css", "resources/js/app.tsx",
            "resources/js/pages/Welcome.tsx", "src/app.rs", "database/migrations/create.rs",
        }
        private = {
            "resources/views/.env.production", "resources/views/production.env",
            "resources/js/nested/compose.env", "resources/css/.env", "resources/views/debug.log",
            "resources/js/queue.sqlite-wal", "resources/css/cache.db", "resources/views/server.pem",
            "resources/js/.env.local.ts", "src/production.env.rs", "database/migrations/.env.local.rs",
            "resources/views/other.html", "resources/js/ignored.txt", "resources/js/production.ENV.ts",
            "resources/js/database.sqlite3.ts", "src/backup.db.rs", "resources/css/server.log.css",
            "resources/js/certificate.pem.ts", "resources/js/secret.key.ts", "resources/js/.env/private.ts",
        }
        with tempfile.TemporaryDirectory() as directory:
            context = Path(directory) / "context"
            exported = Path(directory) / "exported"
            for name in expected | private:
                path = context / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("synthetic")
            shutil.copy(ROOT / ".dockerignore", context)
            (context / "Dockerfile").write_text("FROM scratch\nCOPY . /\n")
            subprocess.run(["docker", "build", "--output", f"type=local,dest={exported}", "."],
                           cwd=context, env=docker_environment(), capture_output=True, check=True, timeout=60)
            copied = {path.relative_to(exported).as_posix() for path in exported.rglob("*") if path.is_file()}
            self.assertEqual(copied, expected)

    def test_experiment_failures_keep_private_fields_out_of_tracebacks(self):
        installation = Lifecycle("test_experiment_replacement")
        installation.env = {"HAA_APP_KEY": "synthetic_key"}
        installation.tokens = [b"synthetic_old", b"synthetic_new"]
        installation.address = "localhost"
        markers = [
            *installation.tokens, b"synthetic_key", b"synthetic_control_marker",
            b"synthetic_model_marker", b"synthetic_description_marker", b"synthetic_payload_marker",
        ]

        def assert_private_failure(operation, reason):
            with self.subTest(reason=reason):
                report = StringIO()
                result = unittest.TextTestRunner(stream=report).run(unittest.FunctionTestCase(operation))
                output = report.getvalue()
                self.assertFalse(any(marker.decode() in output for marker in markers),
                                 "Private data appeared in unittest output")
                self.assertEqual(len(result.failures), 1)
                self.assertEqual(len(result.errors), 0)
                self.assertTrue(reason in output)

        for marker in markers:
            assert_private_failure(lambda: installation.check_diagnostics(marker),
                                   "Disclosure in deployment diagnostics")

        with patch.object(installation, "request", return_value={"props": {
            "status": "Archived", "control": {"name": "", "id": "1", "description": ""},
        }}) as request:
            assert_private_failure(lambda: installation.assert_experiment("/controls/1", ["1"]),
                                   "Control identity changed")
            props = request.return_value["props"]
            props["control"]["name"] = CONTROL_NAME
            assert_private_failure(lambda: installation.assert_experiment("/controls/1", ["1"]),
                                   "Control description changed")
            props["control"].update(description=DESCRIPTION, hasEvidence=True)
            props["models"] = [{"id": "2", "name": ""}]
            ids = ["1", "2", "3", "4"]
            assert_private_failure(lambda: installation.assert_experiment("/controls/1", ids),
                                   "models identity changed")

        with patch(f"{__name__}.HTTPConnection") as connection:
            response = connection.return_value.getresponse.return_value
            response.headers.as_bytes.return_value = b""
            response.read.return_value = b""
            response.status = 503
            assert_private_failure(installation.create_control, "503 != 302")
            assert_private_failure(lambda: installation.create_model("/controls/1"), "503 != 302")
            token = installation.tokens[1].decode()
            assert_private_failure(lambda: installation.reject_invalid_lookup("/api/v1/controls", token),
                                   "503 != 400")


CONTROL_NAME = "synthetic_control_marker"
DESCRIPTION = "synthetic_description_marker"
MODEL_NAME = "synthetic_model_marker"
PAYLOAD = "synthetic_payload_marker"


class Lifecycle(Installation):
    tokens = ()

    @property
    def credentials(self):
        return [*self.tokens, self.env["HAA_APP_KEY"].encode()]

    def request(self, method, path, status, data=None, token=None):
        headers = {"Content-Type": "application/json", "Sec-Fetch-Site": "same-origin"}
        if token:
            headers["Authorization"] = f"Bearer {token}"
        client = HTTPConnection(self.address, timeout=5)
        try:
            client.request(method, path, json.dumps(data) if data else None, headers)
            response = client.getresponse()
            body = response.read()
            check_private(response.headers.as_bytes(), self.credentials)
            check_private(body, self.credentials)
            if response.status >= 400:
                self.check_diagnostics(body)
            self.assertEqual(response.status, status)
            if status == 200:
                if not token:
                    body = body.split(b'type="application/json">', 1)[1].split(b"</script>", 1)[0]
                return json.loads(body)
        finally:
            client.close()

    def assert_experiment(self, path, ids):
        page = self.request("GET", path, 200)["props"]
        self.assertTrue(page["status"] == "Archived")
        control = page["control"]
        self.assertTrue(control["name"] == CONTROL_NAME and control["id"] == ids[0],
                        "Control identity changed")
        self.assertTrue(control["description"] == DESCRIPTION, "Control description changed")
        self.assertTrue(control["hasEvidence"] is True)
        for group, identifier, name, archived in [
            ("models", ids[1], MODEL_NAME, True),
            ("conditions", ids[2], "All", False),
            ("variants", ids[3], "Default", False),
        ]:
            entry, = page[group]
            self.assertTrue(entry["id"] == identifier and entry["name"] == name,
                            f"{group} identity changed")
            self.assertTrue(entry["archived"] is archived and entry["hasEvidence"] is True)

    def create_control(self):
        data = {"name": CONTROL_NAME, "description": DESCRIPTION}
        self.request("POST", "/controls", 302, data)

    def create_model(self, path):
        data = {"name": MODEL_NAME}
        self.request("POST", f"{path}/models", 302, data)

    def reject_invalid_lookup(self, listing, token):
        data = {"unexpected": PAYLOAD}
        self.request("POST", f"{listing}/lookup", 400, data, token)

    def test_experiment_replacement(self):
        self.use_disposable_port()
        self.command(*self.compose, "build", "app")
        old, new = secrets.token_hex(32), secrets.token_hex(32)
        self.tokens = [old.encode(), new.encode()]
        self.env["ANALYTICS_API_TOKEN"] = old
        original = self.start()
        self.create_control()
        listing = "/api/v1/controls"
        initial, = self.request("GET", listing, 200, token=old)
        self.assertTrue(initial["name"] == CONTROL_NAME and initial["archived"] is False)
        control = initial["id"]
        path = f"/controls/{control}"
        self.create_model(path)
        page = self.request("GET", path, 200)["props"]
        ids = [control, *(page[group][0]["id"] for group in ("models", "conditions", "variants"))]
        self.assertTrue(all(ids) and len(set(ids)) == 4)
        self.assertTrue(page["control"]["hasEvidence"] is False)
        self.volume_python("""
import sqlite3, sys
with sqlite3.connect("/data/database.sqlite") as db:
    db.execute("INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, acceptable_ms) "
               "VALUES (?, ?, ?, ?, 1)", sys.argv[1:])
""", *ids)
        self.request("PUT", f"{path}/models/{ids[1]}/archive", 302)
        self.request("PUT", f"{path}/archive", 302)
        before = self.request("GET", listing, 200, token=old)
        self.assertTrue(before == [{"id": control, "name": CONTROL_NAME, "archived": True}])
        self.assert_experiment(path, ids)
        self.stop_and_check_logs(original)

        self.env["ANALYTICS_API_TOKEN"] = new
        replacement = self.start()
        self.assertNotEqual(original, replacement)
        self.request("GET", listing, 401, token=old)
        self.assertTrue(self.request("GET", listing, 200, token=new) == before)
        self.assert_experiment(path, ids)
        self.request("DELETE", f"{path}/archive", 302)
        self.assertTrue(self.request("GET", listing, 200, token=new) == [initial])
        self.reject_invalid_lookup(listing, new)
        self.stop_and_check_logs(replacement)

    def test_invalid_key_retries_without_serving_until_stopped(self):
        self.use_disposable_port()
        self.env["HAA_APP_KEY"] = "invalid-synthetic-key"
        self.command(*self.compose, "up", "--build", "-d")
        container = self.command(*self.compose, "ps", "-aq", "app").decode().strip()
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            state = self.command("docker", "inspect", "-f",
                                 "{{.RestartCount}} {{.State.Health.Status}}", container)
            count, health = state.split()
            self.assertNotEqual(health, b"healthy")
            if int(count) >= 2:
                break
            time.sleep(0.25)
        else:
            self.fail("Docker did not retry startup")
        logs = self.stop_and_check_logs(container)
        self.assertIn(b"Invalid application key", logs)

    def use_disposable_port(self):
        override = self.root / "ports.yaml"
        override.write_text("services:\n  app:\n    ports: !override ['127.0.0.1::8000']\n")
        self.compose.extend(["-f", str(override)])

    def test_upgrade(self):
        self.use_disposable_port()
        print("Building deployment without cached layers", flush=True)
        self.command(*self.compose, "build", "--no-cache", "app")
        original = self.start()
        self.sql("CREATE TABLE synthetic (label TEXT)")
        self.sql("INSERT INTO synthetic VALUES ('synthetic_sunset')")
        # Terminate the process inside the container without issuing a manual Docker stop.
        self.command("docker", "exec", original, "sh", "-c", "kill -TERM 1")
        deadline = time.monotonic() + 70
        while time.monotonic() < deadline:
            state = self.command("docker", "inspect", "-f",
                                 "{{.RestartCount}} {{.State.Health.Status}}", original)
            count, health = state.split()
            if int(count) > 0 and health == b"healthy":
                break
            time.sleep(0.5)
        else:
            self.fail("Application did not recover automatically")
        self.assert_snapshot()
        self.stop_and_check_logs(original)
        self.command("./backup", self.project, self.archive)

        replacement = self.start()
        self.assertNotEqual(original, replacement)
        self.assert_snapshot()
        self.stop_and_check_logs(replacement)

        self.command(*self.compose, "down", "-v")
        self.command(*self.compose, "create", "app")
        self.command("./restore", self.project, self.archive)
        restored = self.start()
        self.assert_snapshot()
        self.stop_and_check_logs(restored)

    def assert_snapshot(self):
        self.assertEqual(self.sql("SELECT * FROM synthetic"), b"[('synthetic_sunset',)]\n")

    def start(self):
        self.command(*self.compose, "up", "--force-recreate", "--wait", "--wait-timeout", "60")
        container = self.command(*self.compose, "ps", "-q", "app").decode().strip()
        self.assertEqual(self.command("docker", "inspect", "-f", "{{.State.Health.Status}}",
                                      container).strip(), b"healthy")
        self.assertEqual(self.sql("SELECT EXISTS(SELECT 1 FROM migrations)"), b"[(1,)]\n")
        self.command("docker", "exec", container, "sh", "-ec", """
            test "$(id -u)" -ne 0
            test "$(find resources/views -type f)" = resources/views/app.html
            test "$APP_ENV" = production
            test "$APP_DEBUG" = false
            test "$RUST_LOG" = off
            test "$OTEL_SDK_DISABLED" = true
        """)
        address = self.command(*self.compose, "port", "app", "8000").decode().strip()
        self.assertRegex(address, r"^127\.0\.0\.1:[0-9]+$")
        connection = HTTPConnection(address, timeout=5)
        try:
            connection.request("GET", "/synthetic_missing?probe=synthetic_query",
                               headers={"User-Agent": "synthetic_agent", "Accept": "application/json"})
            response = connection.getresponse()
            self.assertEqual(response.status, 404)
            self.check_diagnostics(response.read())
        finally:
            connection.close()
        self.address = address
        run_browser(address)
        return container

    def stop_and_check_logs(self, container):
        self.command(*self.compose, "stop")
        self.assertEqual(self.command("docker", "inspect", "-f", "{{.State.Status}}",
                                      container).strip(), b"exited")
        logs = subprocess.run(["docker", "logs", container], env=self.env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=True, timeout=30)
        self.check_diagnostics(logs.stdout)
        self.check_diagnostics(self.command("docker", "inspect", "-f", "{{json .State.Health}}", container))

        return logs.stdout

    def check_diagnostics(self, output):
        markers = [
            b"synthetic_missing", b"synthetic_query", b"synthetic_agent", b"synthetic_sunset",
            CONTROL_NAME.encode(), MODEL_NAME.encode(), DESCRIPTION.encode(), PAYLOAD.encode(),
            *self.credentials,
        ]
        check_private(output, markers)


if __name__ == "__main__":
    run_suite("Lifecycle")
