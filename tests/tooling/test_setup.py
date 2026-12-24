import fcntl
import json
import os
from pathlib import Path
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

from application import ROOT, build_artifact

APP = Path("target/fixture/app")


def interrupt_launch(root, command, signum):
    # Hold the launcher between a successful spawn and Popen returning.
    (root / "sitecustomize.py").write_text(f"""
import os, signal, subprocess, time
from pathlib import Path
original = subprocess.Popen
class SlowReturn(original):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        if isinstance(self.args, list) and {command!r} in self.args[:2]:
            Path(__file__).with_name("group").write_text(str(self.pid))
            deadline = time.monotonic() + 4
            while {command!r} == "dev" and not Path("listening").exists() and time.monotonic() < deadline:
                time.sleep(0.01)
            os.kill(os.getpid(), {int(signum)})
subprocess.Popen = SlowReturn
""")


class Setup(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        shutil.copy(ROOT / "setup", self.root)
        shutil.copy(ROOT / ".env.example", self.root)
        (self.root / ".cargo").mkdir()

    def command(self, name, body):
        path = self.root / name
        path.write_text("#!/bin/sh\n" + body)
        path.chmod(0o755)

    def run_setup(self, *args):
        return subprocess.run(
            ["./setup", *args], cwd=self.root, text=True, capture_output=True,
            env=dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}"),
            timeout=45,
        )

    def assert_orphan_keeps_checkout(self, launcher, *args, tool="cargo", signum=signal.SIGTERM):
        shutil.copy(ROOT / launcher, self.root)
        self.command(tool, """
if test "$1" = --version; then
    case "$0" in */npm) echo 11.0.0 ;; *) echo cargo 1.99.0 ;; esac
    exit 0
fi
touch started
exec sleep 15
""")
        env = dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}")
        process = subprocess.Popen([f"./{launcher}", *args], cwd=self.root, env=env,
                                   start_new_session=True, stdout=subprocess.DEVNULL)
        directory = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY)
        try:
            deadline = time.monotonic() + 10
            while not (self.root / "started").exists():
                self.assertIsNone(process.poll())
                self.assertLess(time.monotonic(), deadline)
                time.sleep(.01)
            process.send_signal(signum)
            self.assertEqual(process.wait(timeout=5), -signum)
            with self.assertRaises(BlockingIOError):
                fcntl.flock(directory, fcntl.LOCK_EX | fcntl.LOCK_NB)
        finally:
            os.close(directory)
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait(timeout=5)

    def test_verify_child_keeps_checkout_after_launcher_termination(self):
        self.assert_orphan_keeps_checkout("verify", "fast", "rust")

    def test_setup_build_keeps_checkout_after_launcher_termination(self):
        self.command("npm", "echo 11.0.0")
        self.assert_orphan_keeps_checkout("setup")

    def test_dev_build_keeps_checkout_after_launcher_termination(self):
        (self.root / ".env").touch()
        (self.root / "storage/app").mkdir(parents=True)
        (self.root / "storage/app/database.sqlite").touch()
        self.assert_orphan_keeps_checkout("dev")

    def test_setup_install_keeps_checkout_after_launcher_termination(self):
        self.assert_orphan_keeps_checkout("setup", tool="npm")

    def test_trial_build_keeps_checkout_after_launcher_is_killed(self):
        (self.root / "public/build").mkdir(parents=True)
        self.assert_orphan_keeps_checkout("trial", "start", "evening", signum=signal.SIGKILL)

    def test_termination_while_starting_disposable_servers(self):
        self.built_checkout()
        interrupt_launch(self.root, "serve", signal.SIGTERM)
        marker = self.root / "group"
        for command, cwd in [(["./setup"], self.root),
                             ([sys.executable, "-B", "tests/tooling/browser.py"], ROOT)]:
            with self.subTest(command=command):
                env = dict(os.environ, PYTHONPATH=str(self.root))
                env.pop("BROWSER_TEST_URL", None)
                if cwd == self.root:
                    env["PATH"] = f"{cwd}:{env['PATH']}"
                result = subprocess.run(command, cwd=cwd, env=env, timeout=30, capture_output=True)
                self.assertNotEqual(result.returncode, 0)
                pid = int(marker.read_text())
                marker.unlink()
                try:
                    os.kill(pid, signal.SIGKILL)
                except ProcessLookupError:
                    continue
                self.fail("Server outlived its launcher")

    def test_unsupported_node_explains_requirement_before_install(self):
        self.command("node", "echo v22.0.0")
        result = self.run_setup()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Node.js 24", result.stderr)

    def test_locked_install_stops_on_failure(self):
        self.command("npm", """
case "$*" in
    --version) echo 11.0.0 ;;
    ci) exit 42 ;;
    *) touch continued ;;
esac
""")
        result = self.run_setup()
        self.assertEqual(result.returncode, 42)
        self.assertFalse((self.root / "continued").exists())

    def test_setup_installs_chromium_and_propagates_failure(self):
        self.command("npm", """
case "$*" in
    --version) echo 11.0.0 ;;
    ci) exit 0 ;;
    "run browser:install") exit 37 ;;
    *) exit 1 ;;
esac
""")
        self.assertEqual(self.run_setup().returncode, 37)

    def test_parallel_and_solo_cargo_settings(self):
        rust = subprocess.check_output(["rustc", "-vV"], text=True)
        host = next(line.removeprefix("host: ") for line in rust.splitlines() if line.startswith("host: "))
        inherited = self.root / "shared"
        overrides = patch.dict(os.environ, CARGO_BUILD_TARGET=host, CARGO_TARGET_DIR=str(inherited / "target"),
                               CARGO_BUILD_BUILD_DIR=str(inherited / "build"))
        overrides.start()
        self.addCleanup(overrides.stop)
        os.environ.pop("CARGO_BUILD_JOBS", None)
        shutil.copy(ROOT / ".cargo/config.toml", self.root / ".cargo")
        self.command("npm", 'echo 11.0.0')
        (self.root / "Cargo.toml").write_text(
            '[package]\nname="renamed-fixture"\nversion="0.1.0"\nedition="2024"\n'
        )
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() { std::process::exit(17); }")
        (self.root / "build.rs").write_text("""
fn main() {
    std::fs::write("jobs", std::env::var("NUM_JOBS").unwrap()).unwrap();
}
""")
        target = str(self.root / "target")
        subprocess.run(
            ["cargo", "build"], cwd=self.root, check=True, capture_output=True,
            env=dict(os.environ, CARGO_TARGET_DIR=target, CARGO_BUILD_BUILD_DIR=target),
        )
        jobs = self.root / "jobs"
        default = jobs.read_text()
        for args, inherited_jobs, expected in [
            (("--parallel",), "3", "6"),
            (("--parallel", "2"), "3", "2"),
            ((), "3", "3"),
            ((), None, default),
        ]:
            if inherited_jobs:
                os.environ["CARGO_BUILD_JOBS"] = inherited_jobs
            else:
                os.environ.pop("CARGO_BUILD_JOBS", None)
            shutil.rmtree(self.root / "target")
            jobs.unlink()
            result = self.run_setup(*args)
            self.assertEqual(result.returncode, 17, result.stderr)
            self.assertEqual(jobs.read_text(), expected)
        self.assertFalse(inherited.exists())

    def built_checkout(self):
        self.command("npm", "echo 11.0.0")
        artifact = build_artifact()
        (self.root / APP).parent.mkdir(parents=True)
        shutil.copy(artifact["executable"], self.root / APP)
        artifact["manifest_path"] = str(self.root / "Cargo.toml")
        artifact["executable"] = str(self.root / APP)
        (self.root / "artifact.json").write_text(json.dumps(artifact))
        self.command("cargo", """
case "$*" in
    --version) echo cargo 1.99.0 ;;
    'build --locked --message-format=json-render-diagnostics') cat artifact.json ;;
    *) exit 1 ;;
esac
""")
        for folder in ("public/build", "resources/views"):
            shutil.copytree(ROOT / folder, self.root / folder)

    def test_setup_creates_key_migrates_and_serves(self):
        self.built_checkout()
        (self.root / APP).rename(self.root / "app")
        self.command(APP, 'if [ "$1" = serve ]; then echo $$ > pid; fi\nexec ./app "$@"')
        result = self.run_setup()
        self.assertEqual(result.returncode, 0, result.stderr)
        with self.assertRaises(ProcessLookupError):
            os.kill(int((self.root / "pid").read_text()), 0)
        self.assertIn("HTTP 200", result.stdout)
        config = (self.root / ".env").read_text()
        self.assertTrue(any(line.startswith("APP_KEY=base64:") for line in config.splitlines()))
        with sqlite3.connect(self.root / "storage/app/database.sqlite") as db:
            db.execute("SELECT count(*) FROM users")
        (self.root / ".env").unlink()
        result = self.run_setup()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(config != (self.root / ".env").read_text())

    def test_commented_quoted_keys_generate_only_when_empty(self):
        self.built_checkout()
        config = self.root / ".env"
        for quote in ("'", '"'):
            with self.subTest(quote=quote):
                config.write_text(f"APP_KEY={quote}{quote} # generate on first run\n")
                result = self.run_setup()
                self.assertEqual(result.returncode, 0, result.stderr)
                generated = config.read_text().strip()
                self.assertTrue(generated.startswith("APP_KEY=base64:"))
                key = generated.removeprefix("APP_KEY=")
                original = f"APP_KEY={quote}{key}{quote} # keep on rerun\n"
                config.write_text(original)
                result = self.run_setup()
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertTrue(config.read_text() == original)

    def test_rerun_preserves_local_configuration_key_and_records(self):
        self.built_checkout()
        result = self.run_setup()
        self.assertEqual(result.returncode, 0, result.stderr)
        config = self.root / ".env"
        original = config.read_bytes() + b"\nSYNTHETIC_SETTING=enabled\n"
        config.write_bytes(original)
        with sqlite3.connect(self.root / "storage/app/database.sqlite") as db:
            db.execute("CREATE TABLE synthetic (id INTEGER)")
            db.execute("INSERT INTO synthetic VALUES (123)")
        result = self.run_setup()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(config.read_bytes() == original)
        with sqlite3.connect(self.root / "storage/app/database.sqlite") as db:
            self.assertEqual(db.execute("SELECT id FROM synthetic").fetchall(), [(123,)])

    def test_server_failure_propagates(self):
        self.built_checkout()
        self.command(APP, 'if [ "$1" = serve ]; then exit 25; fi')
        result = self.run_setup()
        self.assertEqual(result.returncode, 25)
        self.assertNotIn("HTTP 200", result.stdout)

    def test_unsupported_python_explains_requirement_before_install(self):
        (self.root / "sitecustomize.py").write_text("import sys\nsys.version_info = (3, 8, 0)\n")
        self.command("node", "touch checked; echo v22.0.0")
        with patch.dict(os.environ, PYTHONPATH=str(self.root), PYTHONDONTWRITEBYTECODE="1"):
            result = self.run_setup()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Python 3.9", result.stderr)
        self.assertFalse((self.root / "checked").exists())
