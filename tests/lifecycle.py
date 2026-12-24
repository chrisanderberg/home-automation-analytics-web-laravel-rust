"""Rehearse an upgrade in a private, disposable deployment."""
from contextlib import contextmanager, suppress
from http.client import HTTPConnection
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import tempfile
import time
import unittest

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

    def test_disclosure_fails_without_echoing_marker(self):
        with self.assertRaises(AssertionError) as failure:
            check_private(b"diagnostic: synthetic_probe", [b"synthetic_probe"])
        self.assertNotIn("synthetic_probe", str(failure.exception))


class Lifecycle(Installation):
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
        check_private(output, [b"synthetic_missing", b"synthetic_query", b"synthetic_agent",
                               b"synthetic_sunset", self.env["HAA_APP_KEY"].encode()])


if __name__ == "__main__":
    run_suite("Lifecycle")
