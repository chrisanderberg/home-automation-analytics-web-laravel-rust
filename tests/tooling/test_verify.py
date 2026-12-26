import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]


class Verify(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        shutil.copy(ROOT / "verify", self.root)
        for name in ("cargo", "npm"):
            path = self.root / name
            path.write_text("""#!/bin/sh
echo "${0##*/} $*" >> commands
if [ "$1 $2" = "run browser" ]; then printf %s "$BROWSER_TEST_URL" > origin; fi
if [ "$*" = "$FAIL" ]; then exit 42; fi
if [ "$1" = test ] && [ "$3" != absent ]; then echo "test result: ok. 1 passed; 0 failed"; fi
""")
            path.chmod(0o755)

    def verify(self, *args, fail=""):
        return subprocess.run(
            ["./verify", *args], cwd=self.root, text=True, capture_output=True,
            env=dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}", FAIL=fail,
                     BROWSER_TEST_URL="https://stale.invalid",
                     CARGO_TARGET_DIR="shared", CARGO_BUILD_BUILD_DIR="shared"),
            timeout=10,
        )

    def commands(self):
        return (self.root / "commands").read_text().splitlines()

    def test_focused_rust_runs_only_filtered_tests(self):
        result = self.verify("focused", "rust", "controls")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.commands(), ["cargo test --locked controls"])

    def test_empty_rust_selection_fails(self):
        result = self.verify("focused", "rust", "absent")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("No tests", result.stderr)

    def test_fast_rust_checks_format_and_lints_before_testing(self):
        result = self.verify("fast", "rust")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.commands(), [
            "cargo fmt --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
        ])

    def test_fast_frontend_skips_build_and_reports_failing_command(self):
        result = self.verify("fast", "frontend", fail="run check")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("FAILED npm run check (exit 42)", result.stderr)
        self.assertEqual(self.commands(), ["npm run types:check", "npm run check"])

    def add_tooling_suite(self):
        directory = self.root / "tests/tooling"
        directory.mkdir(parents=True)
        (directory / "test_example.py").write_text("""
import unittest

class Example(unittest.TestCase):
    def test_tool(self):
        print("checked tooling")

    def test_another(self):
        print("checked another")
""")

    def test_focused_tooling_selects_one_test(self):
        self.add_tooling_suite()
        result = self.verify("focused", "tooling", "test_tool")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("checked tooling", result.stdout)
        self.assertNotIn("checked another", result.stdout)

    def test_docker_runs_deployment_and_recovery_checks(self):
        (self.root / "tests").mkdir()
        for name in ["lifecycle", "deployment", "recovery"]:
            (self.root / f"tests/{name}.py").write_text(f"print('checked {name}')")
        result = self.verify("docker")
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ["lifecycle", "deployment", "recovery"]:
            self.assertIn(f"checked {name}", result.stdout)

    def test_docker_propagates_lifecycle_failure(self):
        (self.root / "tests").mkdir()
        (self.root / "tests/lifecycle.py").write_text("raise SystemExit(42)")
        result = self.verify("docker")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("exit 42", result.stderr)

    def test_full_includes_build_and_browser_and_tooling(self):
        self.add_tooling_suite()
        result = self.verify("full")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("checked tooling", result.stdout)
        self.assertIn("checked another", result.stdout)
        self.assertEqual(self.commands(), [
            "cargo fmt --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "npm run types:check",
            "npm run check",
            "npm run build",
            "npm run browser",
        ])

    def test_fast_defaults_to_all_suites_without_build(self):
        self.add_tooling_suite()
        result = self.verify("fast")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("checked tooling", result.stdout)
        self.assertIn("cargo test --locked", self.commands())
        self.assertIn("npm run check", self.commands())
        self.assertNotIn("npm run build", self.commands())

    def test_cargo_outputs_stay_local_with_shared_environment(self):
        with open(self.root / "cargo", "a") as script:
            script.write("""
[ "$CARGO_TARGET_DIR" = "$PWD/target" ] || exit 1
[ "$CARGO_BUILD_BUILD_DIR" = "$PWD/target" ] || exit 2
""")
        result = self.verify("focused", "rust", "controls")
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_focused_browser_builds_and_runs_one_journey(self):
        result = self.verify("focused", "browser", "controls")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.commands(), ["npm run build", "npm run browser -- controls"])
        self.assertEqual((self.root / "origin").read_text(), "")

    def test_rejects_unknown_browser_journey_and_private_urls_before_logging(self):
        for args in [
            ["unknown"],
            ["controls", "--url", r"https://example.test\marker"],
            ["controls", "--url", r"http://127.0.0.1\marker/"],
            ["controls", "--url", "https://example.test/marker"],
            ["controls", "--url", "https://example.test#marker"],
            ["controls", "--url", "https://example.test:marker"],
            ["controls", "--url", "http://user:marker@127.0.0.1"],
            ["controls", "--url", "http://127.0.0.1/?marker"],
        ]:
            with self.subTest(args=args):
                result = self.verify("focused", "browser", *args)
                self.assertNotIn("Traceback", result.stderr)
                expected = "Unknown browser journey" if args == ["unknown"] else "HTTP(S) origin"
                self.assertIn(expected, result.stderr)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("marker", result.stderr + result.stdout)
                self.assertFalse((self.root / "commands").exists())

    def test_loopback_url_reaches_browser_without_command_logging(self):
        url = "http://127.0.0.1:8000"
        result = self.verify("focused", "browser", "controls", "--url", url)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.commands(), ["npm run browser -- controls"])
        self.assertNotIn(url, result.stdout + result.stderr)
        self.assertEqual((self.root / "origin").read_text(), url)

    def test_docker_interrupt_waits_for_suite_cleanup(self):
        tests = self.root / "tests"
        tests.mkdir()
        (tests / "lifecycle.py").write_text("""
import os, signal, time
from pathlib import Path

try:
    os.killpg(os.getpgrp(), signal.SIGINT)
except KeyboardInterrupt:
    time.sleep(1)
    Path("removed").touch()
""")
        result = subprocess.run(
            ["./verify", "docker"], cwd=self.root, start_new_session=True,
            capture_output=True, text=True, timeout=10,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.root / "removed").exists())
        self.assertNotIn("deployment.py", result.stdout)

    def test_interrupted_compose_cleanup_retries_before_exiting(self):
        docker = self.root / "docker"
        docker.write_text(f"""#!/bin/sh
case "$*" in
    "context inspect "*) echo unix:///synthetic ;;
    *" down "*)
        if test -f "{self.root}/first"; then
            touch "{self.root}/removed"
            exit 0
        fi
        touch "{self.root}/first"
        kill -TERM "$PPID"
        sleep 0.2
        exit 143 ;;
    *" create "*) exit 1 ;;
    *) exit 2 ;;
esac
""")
        docker.chmod(0o755)
        result = subprocess.run(
            ["python3", "-B", "tests/recovery.py", "Recovery.test_verified_snapshot"], cwd=ROOT,
            env=dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}"),
            capture_output=True, text=True, timeout=15,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Recovery tests interrupted", result.stderr)
        self.assertTrue((self.root / "removed").exists())
