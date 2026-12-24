import json
import os
import re
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import tempfile
import time
import unittest

from git_fixture import git_environment

ROOT = Path(__file__).resolve().parents[2]


class LocalCI(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.env = git_environment()
        self.git("init", "-b", "main")
        self.git("config", "user.name", "Synthetic")
        self.git("config", "user.email", "test@example.invalid")
        shutil.copy(ROOT / "ci", self.root)
        self.script("setup", """
test "$*" = --parallel
test ! -e .env
test ! -e "$(command -v synthetic-worktree-command || true)"
test ! -e "$HOME/development"
test -z "${APP_KEY:-}"
test ! -e "$CARGO_HOME/development"
test ! -e "$npm_config_cache/development"
touch initialized
echo "checkout=$PWD"
echo "home=$HOME"
""")
        self.script("verify", """
test -e initialized
echo "checked $*"
""")
        self.commit()
        self.git("branch", "feature/test")
        self.git("switch", "-c", "candidate")
        (self.root / "README.md").touch()
        self.commit()
        self.args = ["--target", "feature/test", "--scope", "ticket"]

    def git(self, *args):
        return subprocess.check_output(["git", *args], env=self.env, cwd=self.root, text=True,
                                       stderr=subprocess.PIPE).strip()

    def commit(self):
        self.git("add", ".")
        self.git("commit", "-m", "Synthetic change")

    def script(self, name, contents):
        path = self.root / name
        path.write_text("#!/bin/sh\nset -eu\n" + contents)
        path.chmod(0o755)

    def ci(self, command, success=True, docker_config=None):
        env = dict(self.env)
        env.pop("DOCKER_CONFIG", None)
        if docker_config:
            env["DOCKER_CONFIG"] = docker_config
        result = subprocess.run(
            ["./ci", command, *self.args], cwd=self.root, text=True, capture_output=True,
            env=dict(env, HOME=str(self.root), APP_KEY="synthetic",
                     PATH=f"{self.root}:{os.environ['PATH']}",
                     CARGO_HOME=str(self.root), npm_config_cache=str(self.root)), timeout=15,
        )
        self.assertEqual(result.returncode == 0, success, result)
        self.diagnostics = result.stderr
        return result.stdout

    def test_checkout_avoids_dirty_cargo_ancestors(self):
        self.script("verify", "cargo check --offline --quiet")
        (self.root / "Cargo.toml").write_text('[package]\nname = "synthetic"\nversion = "0.1.0"\nedition = "2021"\n')
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text("fn main() {}")
        self.commit()
        (self.root / ".cargo").mkdir()
        (self.root / ".cargo/config.toml").write_text('[build]\nrustc = "/synthetic-missing-rustc"\n')
        self.env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
        for name in ("TMPDIR", "TEMP", "TMP"):
            with self.subTest(name=name):
                for key in ("TMPDIR", "TEMP", "TMP"):
                    self.env.pop(key, None)
                self.env[name] = str(self.root)
                output = self.ci("run")
                checkout = Path(output.split("checkout=")[1].splitlines()[0])
                self.assertNotIn(self.root, checkout.parents)
                self.assertFalse(checkout.exists())

        with tempfile.TemporaryDirectory() as other:
            parent = Path(other)
            shutil.copytree(self.root / ".cargo", parent / ".cargo")
            scratch = parent / "scratch"
            scratch.mkdir()
            self.env["TMPDIR"] = str(scratch)
            self.ci("run")

    def test_ci_rejects_hidden_driver_edits(self):
        self.ci("run")
        self.git("update-index", "--assume-unchanged", "ci")
        with (self.root / "ci").open("a") as driver:
            driver.write("# hidden\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.ci("check", success=False)
        self.ci("run", success=False)

    def test_ci_sets_hosted_flag_for_every_stage(self):
        self.script("setup", 'test "$CI" = true')
        self.script("verify", 'test "$CI" = true && echo "$1 hosted"')
        self.commit()
        self.env["CI"] = "false"
        output = self.ci("run")
        self.assertIn("full hosted", output)
        self.assertIn("docker hosted", output)

    def test_ci_times_each_attempted_stage_even_on_failure(self):
        self.ci("run")
        timing = r"^CI (\w+): [0-9]+\.[0-9]+s$"
        self.assertEqual(re.findall(timing, self.diagnostics, re.MULTILINE), ["setup", "full"])
        self.script("verify", 'test "$1" != docker')
        self.commit()
        self.ci("run", success=False)
        self.assertEqual(re.findall(timing, self.diagnostics, re.MULTILINE),
                         ["setup", "full", "docker"])
        self.ci("check", success=False)

    def test_ci_uses_only_committed_content_and_disposes_checkout(self):
        self.script("verify", "exit 1")
        self.script("synthetic-worktree-command", "exit 1")
        (self.root / ".env").touch()
        (self.root / "development").touch()
        output = self.ci("run")
        self.assertIn("checked full", output)
        self.assertNotIn("checked docker", output)
        for label in ("home=", "checkout="):
            self.assertFalse(Path(output.split(label)[1].splitlines()[0]).exists())

    def test_ci_requires_docker_for_main_or_changed_deployment_files(self):
        (self.root / "Dockerfile").touch()
        self.commit()
        self.assertIn("checked docker", self.ci("run"))
        self.git("rm", "Dockerfile")
        self.commit()
        for scope in ["standalone", "feature"]:
            self.args = ["--target", "main", "--scope", scope]
            self.assertIn("checked docker", self.ci("run"))

    def test_ci_cancellation_waits_for_detached_tooling_cleanup(self):
        marker = self.root / "listening"
        cleaned = self.root / "cleaned"
        self.script("verify", "exec ./verify-suite fast tooling")
        shutil.copy(ROOT / "verify", self.root / "verify-suite")
        suite = self.root / "tests/tooling"
        suite.mkdir(parents=True)
        (suite / "test_listener.py").write_text(f"""
import subprocess, sys, time, unittest
from pathlib import Path

class Detached(unittest.TestCase):
    def test_active(self):
        child = subprocess.Popen([sys.executable, "-c", '''
import socket, time, os
from pathlib import Path
with socket.create_server(("127.0.0.1", 0)) as listener:
    Path({str(marker)!r}).write_text(f"{{os.getpid()}} {{listener.getsockname()[1]}}")
    time.sleep(30)
'''], start_new_session=True)
        self.addCleanup(self.stop, child)
        time.sleep(1)

    def stop(self, child):
        time.sleep(5)
        child.terminate()
        child.wait(timeout=5)
        Path({str(cleaned)!r}).touch()

    def test_later(self):
        Path({str(self.root / "continued")!r}).touch()
""")
        self.commit()
        process = subprocess.Popen(["./ci", "run", *self.args], cwd=self.root, env=self.env,
                                   stderr=subprocess.DEVNULL)
        pid = None
        try:
            deadline = time.monotonic() + 5
            while not marker.exists() or not marker.stat().st_size:
                self.assertLess(time.monotonic(), deadline)
                time.sleep(0.05)
            pid, port = map(int, marker.read_text().split())
            process.terminate()
            self.assertNotEqual(process.wait(timeout=15), 0)
            self.assertTrue(cleaned.exists())
            self.assertFalse((self.root / "continued").exists())
            with socket.create_server(("127.0.0.1", port)):
                pass
            self.ci("check", success=False)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            if pid:
                try:
                    os.killpg(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_interruption_removes_checkout_and_stops_descendants(self):
        marker = self.root / "started"
        self.script("setup", f"""
python3 -c '
import os, signal, socket, time
from pathlib import Path
signal.signal(signal.SIGTERM, signal.SIG_IGN)
with socket.create_server(("127.0.0.1", 0)) as server:
    Path("{marker}").write_text(f"{{os.getpid()}} {{server.getsockname()[1]}} {{Path.cwd().parent}}")
    time.sleep(30)
' &
wait
""")
        self.commit()
        for signum in (signal.SIGHUP, signal.SIGTERM):
            with self.subTest(signum=signum):
                marker.unlink(missing_ok=True)
                process = subprocess.Popen(["./ci", "run", *self.args], cwd=self.root,
                                           env=dict(self.env, TMPDIR=str(self.root)),
                                           stderr=subprocess.DEVNULL)
                pid = None
                try:
                    deadline = time.monotonic() + 5
                    while not marker.exists() or not marker.stat().st_size:
                        self.assertLess(time.monotonic(), deadline)
                        time.sleep(0.05)
                    pid, port, directory = marker.read_text().split(" ", 2)
                    process.send_signal(signum)
                    self.assertNotEqual(process.wait(timeout=12), 0)
                    self.assertFalse(Path(directory).exists())
                    with socket.create_server(("127.0.0.1", int(port))):
                        pass
                    self.ci("check", success=False)
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                    if pid:
                        try:
                            os.kill(int(pid), signal.SIGKILL)
                        except ProcessLookupError:
                            pass

    def test_ci_failure_invalidates_previous_success_for_same_candidate(self):
        switch = self.root / "stop"
        self.script("verify", f'test ! -e "{switch}"')
        self.commit()
        self.ci("check", success=False)
        self.ci("run")
        receipt = json.loads(self.ci("check"))
        self.assertEqual(receipt["commit"], self.git("rev-parse", "HEAD"))
        self.assertEqual(receipt["target_tip"], self.git("rev-parse", "feature/test"))
        self.assertEqual(receipt["checks"], ["full", "docker"])
        switch.touch()
        shadow = self.root / "json.py"
        shadow.write_text("raise SystemExit(1)")
        self.ci("run", success=False)
        shadow.unlink()
        self.ci("check", success=False)

    def test_ci_rejects_changed_scope_target_revision_and_driver(self):
        self.ci("run")
        self.args = ["--target", "main", "--scope", "feature"]
        self.ci("check", success=False)
        self.args = ["--target", "feature/test", "--scope", "ticket"]
        self.git("branch", "-f", "feature/test", "HEAD")
        self.ci("check", success=False)
        self.git("branch", "-f", "feature/test", "main")
        with (self.root / "ci").open("a") as driver:
            driver.write("# dirty\n")
        self.ci("run", success=False)
        self.git("restore", "ci")
        self.ci("check", success=False)
        self.ci("run")
        self.git("commit", "--allow-empty", "-m", "new candidate")
        self.ci("check", success=False)

    def test_ci_target_motion_during_checks_leaves_no_receipt(self):
        self.script("verify", f'git -C "{self.root}" branch -f feature/test candidate')
        self.commit()
        self.ci("run", success=False)
        self.assertEqual(self.git("rev-parse", "feature/test"), self.git("rev-parse", "candidate"))
        self.git("branch", "-f", "feature/test", "main")
        self.ci("check", success=False)

    def test_only_docker_check_uses_original_client_configuration(self):
        self.script("verify", 'echo "$1 config=${DOCKER_CONFIG:-}"')
        self.commit()
        for explicit in (None, str(self.root / "custom")):
            output = self.ci("run", docker_config=explicit)
            self.assertIn("full config=\n", output)
            self.assertIn(f"docker config={explicit or self.root / '.docker'}\n", output)

    def test_ci_docker_files_are_readable_by_runtime_user(self):
        self.script("docker-entrypoint", "exit 0")
        views = self.root / "resources/views"
        views.mkdir(parents=True)
        (views / "example").touch()
        self.script("verify", """
test "$(stat -c %a docker-entrypoint)" = 755
test "$(stat -c %a resources/views)" = 755
test "$(stat -c %a resources/views/example)" = 644
""")
        self.commit()
        self.ci("run")

    def test_ci_shared_deployment_inputs_trigger_docker(self):
        for name in ("verify", "setup", "tests/tooling/application.py",
                     "tests/tooling/browser.py", "tests/browser.ts", ".cargo/config.toml", "maintenance.py"):
            with self.subTest(name=name):
                self.git("branch", "-f", "feature/test", "HEAD")
                path = self.root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                with path.open("a") as source:
                    source.write("# synthetic change\n")
                self.commit()
                self.assertIn("checked docker", self.ci("run"))
