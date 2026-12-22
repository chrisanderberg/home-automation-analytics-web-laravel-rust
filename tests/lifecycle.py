"""Rehearse an upgrade in a private, disposable deployment."""
from http.client import HTTPConnection
import signal
import subprocess
import sys
import unittest

from recovery import Installation, ROOT


def check_private(output, markers):
    if any(marker in output for marker in markers):
        raise AssertionError("Disclosure in deployment diagnostics")


class Privacy(unittest.TestCase):
    def test_disclosure_fails_without_echoing_marker(self):
        with self.assertRaises(AssertionError) as failure:
            check_private(b"diagnostic: synthetic_probe", [b"synthetic_probe"])
        self.assertNotIn("synthetic_probe", str(failure.exception))


class Lifecycle(Installation):
    def test_upgrade(self):
        override = self.root / "ports.yaml"
        override.write_text("services:\n  app:\n    ports: !override ['127.0.0.1::8000']\n")
        self.compose.extend(["-f", str(override)])
        print("Building deployment without cached layers", flush=True)
        self.command(*self.compose, "build", "--no-cache", "app")
        original = self.start()
        self.sql("CREATE TABLE synthetic (label TEXT)")
        self.sql("INSERT INTO synthetic VALUES ('synthetic_sunset')")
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
        subprocess.run(["./verify", "focused", "browser", "welcome", "--url", f"http://{address}"],
                       cwd=ROOT, check=True, timeout=60)
        return container

    def stop_and_check_logs(self, container):
        self.command(*self.compose, "stop")
        logs = subprocess.run(["docker", "logs", container], env=self.env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=True)
        self.check_diagnostics(logs.stdout)
        self.check_diagnostics(self.command("docker", "inspect", "-f", "{{json .State.Health}}", container))

    def check_diagnostics(self, output):
        check_private(output, [b"synthetic_missing", b"synthetic_query", b"synthetic_agent",
                               b"synthetic_sunset", self.env["HAA_APP_KEY"].encode()])


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    unittest.main()
