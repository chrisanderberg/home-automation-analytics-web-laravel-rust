import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

from application import ROOT
from browser import application


def run_welcome(url, **env):
    return subprocess.run(
        ["./verify", "focused", "browser", "welcome", "--url", url],
        cwd=ROOT, text=True, capture_output=True, timeout=30,
        env=dict(os.environ, **env),
    )


class Browser(unittest.TestCase):
    def test_unsupported_width(self):
        with tempfile.NamedTemporaryFile() as database:
            for scenario in ([], ["empty"]):
                with self.subTest(scenario=scenario):
                    result = subprocess.run(
                        ["node", "tests/browser.ts", "http://127.0.0.1", "1024", database.name, *scenario],
                        env=dict(PATH=os.environ["PATH"], PLAYWRIGHT_BROWSERS_PATH="0"),
                        cwd=ROOT, text=True, capture_output=True, timeout=30,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("require a supported viewport width", result.stderr)
                    self.assertNotIn("1024", result.stderr)

    def test_supplied_url_interruption_reaps_node(self):
        for signum in (signal.SIGTERM, signal.SIGHUP):
            with self.subTest(signum=signum), tempfile.TemporaryDirectory() as directory:
                marker = Path(directory) / "started"
                node = Path(directory) / "node"
                node.write_text(f"""#!{sys.executable}
import os, time
from pathlib import Path
Path({str(marker)!r}).write_text(str(os.getpid()))
time.sleep(30)
""")
                node.chmod(0o755)
                runner = subprocess.Popen(
                    [sys.executable, "-B", "tests/tooling/browser.py"], cwd=ROOT,
                    env=dict(PATH=directory, BROWSER_TEST_URL="http://127.0.0.1"),
                    start_new_session=True,
                )
                try:
                    deadline = time.monotonic() + 5
                    while not marker.exists() or not marker.stat().st_size:
                        self.assertLess(time.monotonic(), deadline)
                        time.sleep(0.05)
                    runner.send_signal(signum)
                    self.assertNotEqual(runner.wait(timeout=8), 0)
                    with self.assertRaises(ProcessLookupError):
                        os.kill(int(marker.read_text()), 0)
                finally:
                    try:
                        os.killpg(runner.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    runner.wait()

    def test_supplied_url_runs_both_viewports(self):
        with application() as url:
            result = run_welcome(url)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Chromium welcome 1280x800", result.stdout)
        self.assertIn("Chromium welcome 375x812", result.stdout)

    def fixture(self, fixture):
        (fixture / "public").mkdir()
        (fixture / "public/build").symlink_to(ROOT / "public/build")
        views = fixture / "resources/views"
        views.mkdir(parents=True)
        return views / "app.html"

    def test_cross_origin_image_fails_privately(self):
        with tempfile.TemporaryDirectory() as directory, socket.create_server(("127.0.0.1", 0)) as listener:
            fixture = Path(directory)
            template = (ROOT / "resources/views/app.html").read_text()
            image = f'<img src="http://127.0.0.1:{listener.getsockname()[1]}/synthetic-private">'
            self.fixture(fixture).write_text(template.replace("</body>", image + "</body>"))
            with patch("browser.ROOT", fixture), application() as url:
                result = run_welcome(url)
            listener.setblocking(False)
            with self.assertRaises(BlockingIOError):
                listener.accept()
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("cross-origin", result.stderr)
            self.assertNotIn("synthetic-private", result.stdout + result.stderr)

    def test_keyboard_failure_is_private_and_disposable(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            self.fixture(fixture).write_text("""
<h1>Evening lighting</h1>
<a href="/">Synthetic payload marker</a>
<label><input type="radio" checked>±5 min</label>
""")
            scratch = fixture / "scratch"
            scratch.mkdir()
            with patch("browser.ROOT", fixture), patch("tempfile.tempdir", str(scratch)):
                with application() as url:
                    result = run_welcome(
                        url, DEBUG="pw:api", APP_KEY="Synthetic secret marker",
                    )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Tab to timing window", result.stderr)
            self.assertNotIn("Synthetic", result.stdout + result.stderr)
            self.assertNotIn(url, result.stdout + result.stderr)
            self.assertEqual(list(scratch.iterdir()), [])
            with self.assertRaises(ConnectionRefusedError):
                socket.create_connection(("127.0.0.1", int(url.rstrip("/").split(":")[-1])), 1)

    def test_preparation_failure_keeps_cargo_diagnostics_private(self):
        with tempfile.TemporaryDirectory() as directory:
            cargo = Path(directory) / "cargo"
            cargo.write_text("#!/bin/sh\necho 'Synthetic private marker' >&2\nexit 1\n")
            cargo.chmod(0o755)
            result = subprocess.run(
                [sys.executable, "-B", "tests/tooling/browser.py"], cwd=ROOT,
                env=dict(PATH=directory), text=True, capture_output=True, timeout=10,
            )
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Synthetic", result.stdout + result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertIn("Browser build", result.stderr)

    def test_controls_require_an_existing_disposable_database_before_navigation(self):
        with tempfile.TemporaryDirectory() as directory:
            missing = Path(directory) / "synthetic-private.sqlite"
            for args in ([], [str(missing)], [directory]):
                with self.subTest(args=args):
                    result = subprocess.run(
                        ["node", "tests/browser.ts", "http://127.0.0.1:1", "1280", *args],
                        cwd=ROOT, text=True, capture_output=True, timeout=10,
                        env=dict(PATH=os.environ["PATH"], PLAYWRIGHT_BROWSERS_PATH="0"),
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("existing disposable SQLite file", result.stderr)
                    self.assertNotIn(directory, result.stderr)
                    self.assertFalse(missing.exists())

    def test_missing_node_reports_journey_stage(self):
        result = subprocess.run(
            [sys.executable, "-B", "tests/tooling/browser.py"], cwd=ROOT,
            env=dict(PATH="", BROWSER_TEST_URL="http://127.0.0.1"), text=True, capture_output=True, timeout=10,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Browser journey failed", result.stderr)

    def test_missing_assets_report_copy_stage(self):
        with tempfile.TemporaryDirectory() as directory, patch("browser.ROOT", Path(directory)):
            with self.assertRaisesRegex(SystemExit, "Browser asset copy failed"), application():
                self.fail("Started without assets")

    def test_malformed_url_reports_parsing_without_echoing_input(self):
        result = subprocess.run(
            [sys.executable, "-B", "tests/tooling/browser.py"], cwd=ROOT,
            env=dict(os.environ, BROWSER_TEST_URL="synthetic-private"), text=True, capture_output=True, timeout=30,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("parse target URL", result.stderr)
        self.assertNotIn("synthetic-private", result.stderr)
