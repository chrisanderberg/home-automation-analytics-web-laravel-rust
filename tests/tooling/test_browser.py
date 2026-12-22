import os
from pathlib import Path
import socket
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from application import ROOT
from browser import application


class Browser(unittest.TestCase):
    def test_supplied_url_runs_both_viewports(self):
        with application() as url:
            result = subprocess.run(
                ["./verify", "focused", "browser", "welcome", "--url", url],
                cwd=ROOT, text=True, capture_output=True, timeout=30,
            )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Chromium welcome 1280x800", result.stdout)
        self.assertIn("Chromium welcome 375x812", result.stdout)

    def test_keyboard_failure_is_private_and_disposable(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            (fixture / "public").mkdir()
            (fixture / "public/build").symlink_to(ROOT / "public/build")
            views = fixture / "resources/views"
            views.mkdir(parents=True)
            (views / "app.html").write_text("""
<h1>Let's get started</h1>
<a href="/">Synthetic payload marker</a>
<a href="/">Documentation</a>
""")
            scratch = fixture / "scratch"
            scratch.mkdir()
            with patch("browser.ROOT", fixture), patch("tempfile.tempdir", str(scratch)):
                with application() as url:
                    result = subprocess.run(
                        ["./verify", "focused", "browser", "welcome", "--url", url],
                        cwd=ROOT, text=True, capture_output=True, timeout=30,
                        env=dict(os.environ, DEBUG="pw:api", APP_KEY="Synthetic secret marker"),
                    )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Tab to Documentation", result.stderr)
            self.assertNotIn("Synthetic", result.stdout + result.stderr)
            self.assertNotIn(url, result.stdout + result.stderr)
            self.assertEqual(list(scratch.iterdir()), [])
            with self.assertRaises(ConnectionRefusedError):
                socket.create_connection(("127.0.0.1", int(url.rstrip("/").split(":")[-1])), 1)
