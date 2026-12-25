from contextlib import contextmanager
from http.client import HTTPConnection
import errno
import hashlib
import ipaddress
import json
import os
from pathlib import Path
import re
import select
import shutil
import signal
import socket
import subprocess
import time
import unittest
from urllib.parse import urlsplit

import browser
import test_setup
import test_sqlite


class Trial(unittest.TestCase):
    def setUp(self):
        fixture = test_setup.Setup()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        self.root = fixture.root
        for name in ("trial", "dev"):
            shutil.copy(test_setup.ROOT / name, self.root)
        fixture.built_checkout()
        self.env = dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}")

    def launch(self, name, *args):
        return subprocess.Popen(
            ["./trial", "start", name, *args], cwd=self.root, env=self.env,
            stdout=subprocess.PIPE, text=True, start_new_session=True,
        )

    @contextmanager
    def start(self, name, *args, shutdown_timeout=10):
        process = self.launch(name, *args)
        timed_out = False
        try:
            self.assertTrue(select.select([process.stdout], [], [], 30)[0])
            guide = process.stdout.readline()
            self.assertIn(f"./trial reset {name}", guide)
            self.assertIn("Expect", guide)
            url = urlsplit(guide.split()[0])
            self.assertTrue(ipaddress.ip_address(url.hostname).is_loopback)
            yield url, guide
        finally:
            try:
                process.terminate()
                process.wait(timeout=shutdown_timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
                # Include the trial's server if its parent stalled before cleanup.
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait()
            finally:
                process.stdout.close()
        self.assertFalse(timed_out, "Trial shutdown timed out")
        self.assertEqual(process.returncode, 0, "Trial shutdown failed")

    def test_signal_during_launch_releases_trial_lock(self):
        for stage, signum in (("serve", signal.SIGTERM), ("serve", signal.SIGINT), ("migrate", signal.SIGTERM)):
            with self.subTest(stage=stage, signum=signum):
                if stage == "migrate":
                    app = self.root / test_setup.APP
                    app.rename(self.root / "app")
                    app.write_text(f'#!/bin/sh\nif [ "$1" = migrate ]; then sleep 1; fi\nexec "{self.root}/app" "$@"\n')
                    app.chmod(0o755)
                test_setup.interrupt_launch(self.root, stage, signum)
                self.env["PYTHONPATH"] = str(self.root)
                process = self.launch("alpha")
                try:
                    self.assertEqual(process.wait(timeout=10), 0)
                    self.assertTrue((self.root / "group").exists())
                    self.assertEqual(self.command("reset", "alpha").returncode, 0)
                finally:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    process.wait()
                    process.stdout.close()
                    (self.root / "group").unlink(missing_ok=True)

    def test_orphaned_server_still_protects_the_trial(self):
        process = self.launch("alpha")
        try:
            self.assertTrue(select.select([process.stdout], [], [], 30)[0])
            url = urlsplit(process.stdout.readline().split()[0])
            process.kill()
            process.wait(timeout=5)
            self.get(url)
            for action in ("reset", "retire"):
                self.assertIn("Stop this trial", self.command(action, "alpha").stderr)
        finally:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()
            process.stdout.close()

    def test_stalled_shutdown_preserves_original_failure(self):
        (self.root / "trial").write_text("""#!/bin/sh
trap '' TERM
echo "http://127.0.0.1:8000 Expect test ./trial reset alpha"
exec sleep 3
""")
        with self.assertRaisesRegex(AssertionError, "original failure"):
            with self.start("alpha", shutdown_timeout=0.1):
                self.fail("original failure")
        with self.assertRaisesRegex(AssertionError, "shutdown"):
            with self.start("alpha", shutdown_timeout=0.1):
                pass

    def get(self, url, headers=None, path="/"):
        connection = HTTPConnection(url.netloc, timeout=5)
        try:
            connection.request("GET", path, headers=headers or {})
            response = connection.getresponse()
            self.assertEqual(response.status, 200)
            return response.read().decode(), response.headers
        finally:
            connection.close()

    def test_recovers_persisted_model(self):
        selection = self.root / "storage/app/trials/alpha/model"
        selection.parent.mkdir(parents=True)
        for value, expected in [(b"", "Sunset"), (b"unknown", "Sunset"), (b"\xff", "Sunset"),
                                (b"fixed\n", "Fixed time")]:
            with self.subTest(value=value):
                selection.write_bytes(value)
                with self.start("alpha") as (url, _):
                    self.assertIn(expected, self.get(url)[0])

    def test_retry_scenario_after_interrupted_directory_creation(self):
        root = self.root / "storage/app/trials/alpha"
        root.mkdir(parents=True)
        with self.start("alpha", "--scenario", "empty") as (url, _):
            self.assertIn("Empty collection", self.get(url)[0])
        self.assertIn("different scenario", self.command("start", "alpha", "--scenario", "populated").stderr)

    def test_scenario_refuses_lighting_and_unmarked_data(self):
        with self.start("lighting") as (_, guide):
            self.assertIn("Evening lighting", guide)
        partial = self.root / "storage/app/trials/partial"
        partial.mkdir()
        (partial / ".sentinel").touch()
        for name in ("lighting", "partial"):
            with self.subTest(name=name):
                self.assertIn("different scenario", self.command("start", name, "--scenario", "empty").stderr)

    def test_interrupted_reset_keeps_selected_scenario(self):
        # Interrupt destructive cleanup on either side of database removal.
        (self.root / "sitecustomize.py").write_text("""
import os
from pathlib import Path
import signal

def interrupt_cleanup(remove):
    def interrupted(path, *args, **kwargs):
        target = Path(path).absolute()
        if target == trial / "database.sqlite" and os.environ["INTERRUPT"] == "before":
            os.kill(os.getpid(), signal.SIGTERM)
        remove(path, *args, **kwargs)
        if target in (trial, trial / "database.sqlite"):
            os.kill(os.getpid(), signal.SIGTERM)
    return interrupted

trial = Path.cwd() / "storage/app/trials/alpha"
os.rmdir = interrupt_cleanup(os.rmdir)
os.unlink = interrupt_cleanup(os.unlink)
""")
        with self.start("other", "--model", "fixed") as (other, _):
            for scenario in ("empty", "populated"):
                options = ("--scenario", scenario)
                with self.start("alpha", *options) as (original, _):
                    self.assertEqual(browser.journey(original.geturl(), "375", "", scenario), 0)
                for timing, retry in (("after", ()), ("before", options)):
                    result = subprocess.run(
                        ["./trial", "reset", "alpha"], cwd=self.root, timeout=10,
                        env=dict(self.env, PYTHONPATH=str(self.root), INTERRUPT=timing),
                    )
                    self.assertEqual(result.returncode, -signal.SIGTERM)
                    with self.start("alpha", *retry) as (url, guide):
                        self.assertIn(f"{scenario.title()} collection", guide)
                        self.assertEqual(url, original)
                        html = self.get(url)[0]
                        self.assertNotIn("Test fan", html)
                        self.assertEqual("Garden lights" in html, scenario == "populated")
                        self.assertIn("Fixed time", self.get(other)[0])
                        width = "1280" if retry else "375"
                        self.assertEqual(browser.journey(url.geturl(), width, "", scenario), 0)
                self.assertEqual(self.command("retire", "alpha").returncode, 0)

    def test_empty_scenario_survives_restart_and_reset(self):
        for options in [("--scenario", "empty"), (), ()]:
            with self.start("alpha", *options) as (url, guide):
                self.assertIn("Empty collection", self.get(url)[0])
                self.assertIn("Empty collection", guide)
            if not options:
                self.assertEqual(self.command("reset", "alpha").returncode, 0)
        self.assertEqual(self.command("retire", "alpha").returncode, 0)
        with self.start("alpha") as (_, guide):
            self.assertIn("Evening lighting", guide)

    def runtime_session(self):
        root = self.root / "storage/app/trials/sample"
        directory = Path("/dev/shm") / f"haa-trials-{os.getuid()}"
        return directory / hashlib.sha256(os.fsencode(root)).hexdigest()

    def test_discovery_rejects_unrelated_ready_listener(self):
        root = self.root / "storage/app/trials/sample"
        root.mkdir(parents=True)
        (root / "populated").touch()
        (root / "initialized").touch()
        (self.root / test_setup.APP).write_text("""#!/bin/sh
if [ "$1" = serve ]; then exec sleep 20; fi
""")
        host = "127.0.0.2"
        with socket.socket() as listener:
            listener.bind((host, 0))
            listener.listen()
            listener.settimeout(5)
            # Simulate another process winning the bind after port selection.
            with (self.root / "dev").open("a") as dev:
                dev.write(f"""
def loopback_identity(root):
    return "{host}", "sample"

def port(host, preferred, leases):
    return {listener.getsockname()[1]}
""")
            process = self.launch("sample")
            try:
                with listener.accept()[0] as connection:
                    connection.settimeout(5)
                    with connection.makefile("rb") as stream:
                        for line in stream:
                            if line == b"\r\n":
                                break
                            self.assertFalse(line.lower().startswith(b"authorization:"))
                    connection.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                self.assertTrue(select.select([process.stdout], [], [], 5)[0])
                self.assertFalse(self.runtime_session().exists())
                self.assertEqual(process.stdout.readline(), "")
                self.assertNotEqual(process.wait(timeout=5), 0)
            finally:
                process.terminate()
                process.wait(timeout=5)
                process.stdout.close()

    def test_discovery_draining_child_does_not_send_to_reused_port_after_prompt(self):
        root = self.root / "storage/app/trials/sample"
        root.mkdir(parents=True)
        (root / "populated").touch()
        (root / "initialized").touch()
        (self.root / test_setup.APP).write_text('''#!/usr/bin/python3
import json, signal, sys
from http.server import BaseHTTPRequestHandler, HTTPServer

if sys.argv[1] != "serve":
    sys.exit()

timer = dict(name="Timer", id="00000000-0000-4000-8000-000000000001", archived=False)
responses = iter([{}, [], dict(control=timer, models=[timer], conditions=[], variants=[]), timer, None])

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        result = next(responses)
        if result is None:
            self.server.server_close()
        self.send_response(404 if result is None else 200)
        self.end_headers()
        self.wfile.write(json.dumps(result).encode())

    do_POST = do_GET

with HTTPServer((sys.argv[3], int(sys.argv[5])), Handler) as server:
    for _ in range(5):
        server.handle_request()
signal.pause()
''')
        with self.start("sample") as (url, _), subprocess.Popen(
            ["./trial", "discover", "sample"], cwd=self.root, env=self.env,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        ) as command:
            try:
                self.read_prompt(command)
                with socket.create_server((url.hostname, url.port)) as replacement:
                    replacement.settimeout(5)
                    command.stdin.write("\n")
                    command.stdin.flush()
                    with replacement.accept()[0] as connection:
                        connection.settimeout(5)
                        self.assertFalse(connection.recv(1))
                _, errors = command.communicate(timeout=5)
                self.assertNotEqual(command.returncode, 0)
                self.assertIn("./trial start sample", errors)
            finally:
                if command.poll() is None:
                    command.kill()

    def test_discovery_interrupted_session_does_not_send_to_reused_port(self):
        process = self.launch("sample", "--scenario", "populated")
        try:
            url = urlsplit(self.read_prompt(process, timeout=30, marker=b"Expect").split()[0])
        finally:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=5)
            process.stdout.close()
        with socket.socket() as listener:
            listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            listener.settimeout(5)
            # The server may still be releasing its socket after the launcher exits.
            deadline = time.monotonic() + 5
            while True:
                try:
                    listener.bind((url.hostname, url.port))
                    break
                except OSError as error:
                    if error.errno != errno.EADDRINUSE or time.monotonic() >= deadline:
                        raise
                    time.sleep(0.05)
            listener.listen()
            result = self.command("discover", "sample", input="")
            self.assertNotEqual(result.returncode, 0)
            with listener.accept()[0] as connection:
                connection.settimeout(5)
                self.assertFalse(connection.recv(1))
        self.assertEqual(self.command("reset", "sample").returncode, 0)
        self.assertFalse(self.runtime_session().exists())

    def test_discovery_session_is_private_and_isolated(self):
        session = self.runtime_session()
        with self.start("sample", "--scenario", "populated"):
            self.assertEqual(session.parent.stat().st_mode & 0o777, 0o700)
            self.assertEqual(session.stat().st_mode & 0o777, 0o600)
            storage = self.root / "storage/app/trials/sample"
            self.assertFalse(any(path.name.startswith("discovery") for path in storage.iterdir()))
            self.assertIn("Start a local", self.command("discover", "other", input="").stderr)
            other = Trial()
            self.addCleanup(other.doCleanups)
            other.setUp()
            self.assertIn("Start a local", other.command("discover", "sample", input="").stderr)
            self.assertIn("press Enter", self.command("discover", "sample", input="").stderr)
        self.assertFalse(session.exists())

    def test_evidence_rehearsal(self):
        self.rehearse_evidence("375")

    def test_desktop_evidence_rehearsal(self):
        self.rehearse_evidence("1280")

    def rehearse_evidence(self, width):
        with self.start("sample", "--scenario", "populated") as (url, guide):
            self.assertTrue("./trial send sample" in guide)
            self.assertEqual(browser.journey(url.geturl(), width, str(self.root), "rehearsal"), 0)
        with self.start("sample") as (url, _):
            self.assertEqual(browser.journey(url.geturl(), width, str(self.root), "restarted"), 0)

    def assert_recovery_command(self, output, expected_action):
        actions = re.findall(r"\./trial (\w+) sample", output)
        self.assertTrue(actions == [expected_action], "Wrong recovery command")

    def assert_sender_output_private(self, output):
        self.assertTrue(re.search(
            r"(?i)authorization|bearer|[0-9a-f]{64}|[0-9a-f-]{36}|acceptable_ms|control_id|traceback",
            output,
        ) is None, "Private sender output detected")

    def test_sender_privacy_failure_hides_matched_value(self):
        marker = "ab12" * 9
        with self.assertRaises(AssertionError) as failure:
            self.assert_sender_output_private(f"Unexpected output: {marker}")
        message = str(failure.exception)
        self.assertTrue(marker not in message, "Privacy assertion exposed the matched value")
        self.assertTrue("Private sender output detected" in message)

    def test_interrupted_sender_guidance(self):
        with self.start("sample", "--scenario", "populated"):
            self.assertEqual(self.command("send", "sample").returncode, 0)
            (self.root / "sitecustomize.py").write_text("""
from http.client import HTTPConnection
import os

connect = HTTPConnection.connect
remaining = int(os.environ["FAIL_CONNECTION"])

def interrupt(connection):
    global remaining
    remaining -= 1
    if remaining == 0:
        raise ConnectionError("private diagnostic")
    connect(connection)

HTTPConnection.connect = interrupt
""")
            for action, connection, recovery in (
                ("send", 1, "send"),  # Discovery failed with an older accepted key.
                ("retry", 1, "retry"),
                ("send", 2, "retry"),  # Submission failed after saving the new key.
            ):
                with self.subTest(action=action, connection=connection):
                    self.env.update(PYTHONPATH=str(self.root), FAIL_CONNECTION=str(connection))
                    result = self.command(action, "sample")
                    self.assertNotEqual(result.returncode, 0)
                    output = result.stdout + result.stderr
                    self.assert_sender_output_private(output)
                    self.assertFalse("private diagnostic" in output, "Sender exposed an exception message")
                    self.assert_recovery_command(output, recovery)
            del self.env["PYTHONPATH"]
            blocked = self.command("send", "sample")
            self.assertNotEqual(blocked.returncode, 0)
            self.assertTrue("./trial retry sample" in blocked.stderr, "Missing named retry command")
            self.assertTrue("Accepted" in self.command("retry", "sample").stdout)

    def test_sender_loses_listener_after_discovery(self):
        (self.root / "sitecustomize.py").write_text("""
from http.client import HTTPConnection
import fcntl
import os
import sys

connect = HTTPConnection.connect

def lose_listener(connection):
    connect(connection)
    # Discovery succeeded. Simulate losing ownership on the next connection.
    HTTPConnection.connect = reconnect

def reconnect(connection):
    connect(connection)
    if os.environ["LOSS"] == "lock":
        fcntl.flock = lambda *args: None
    else:
        os.path.samestat = lambda *args: False
    connection.send = lambda data: sys.exit("Unexpected write")

HTTPConnection.connect = lose_listener
""")
        for loss in ("lock", "lease"):
            with self.subTest(loss=loss):
                with self.start(loss, "--scenario", "populated"):
                    self.env.update(PYTHONPATH=str(self.root), LOSS=loss)
                    result = self.command("send", loss)
                    del self.env["PYTHONPATH"]
                    self.assertNotEqual(result.returncode, 0)
                    output = result.stdout + result.stderr
                    self.assert_sender_output_private(output)
                    self.assertTrue(f"./trial start {loss}" in output and f"./trial retry {loss}" in output,
                                    "Expected restart and named retry after losing the listener")
                with self.start(loss):
                    self.assertTrue("Accepted" in self.command("retry", loss).stdout)
                    self.assertTrue("Duplicate" in self.command("retry", loss).stdout)

    def test_sender_ctrl_c(self):
        with self.start("sample", "--scenario", "populated"):
            self.assertEqual(self.command("send", "sample").returncode, 0)
            (self.root / "sitecustomize.py").write_text("""
from http.client import HTTPConnection
import os
import signal

getresponse = HTTPConnection.getresponse
remaining = int(os.environ["INTERRUPT_RESPONSE"])

def interrupt(connection):
    global remaining
    response = getresponse(connection)
    remaining -= 1
    if remaining == 0:
        # The server has replied but the sender has not seen the acknowledgment.
        signal.raise_signal(signal.SIGINT)
    return response

HTTPConnection.getresponse = interrupt
""")
            for response, recovery in ((1, "send"), (2, "retry")):
                with self.subTest(response=response):
                    self.env.update(PYTHONPATH=str(self.root), INTERRUPT_RESPONSE=str(response))
                    result = self.command("send", "sample")
                    self.assertNotEqual(result.returncode, 0)
                    output = result.stdout + result.stderr
                    self.assert_sender_output_private(output)
                    self.assert_recovery_command(output, recovery)
            del self.env["PYTHONPATH"]
            self.assertNotEqual(self.command("send", "sample").returncode, 0)
            self.assertTrue("Duplicate" in self.command("retry", "sample").stdout)

    def test_sender_ctrl_c_at_rename(self):
        with self.start("sample", "--scenario", "populated"):
            self.assertEqual(self.command("send", "sample").returncode, 0)
            (self.root / "sitecustomize.py").write_text("""
from pathlib import Path
import os
import signal

replace = Path.replace

def interrupt(path, target):
    if os.environ["INTERRUPT_AT"] == "before " + target.name:
        signal.raise_signal(signal.SIGINT)
    result = replace(path, target)
    if os.environ["INTERRUPT_AT"] == "after " + target.name:
        signal.raise_signal(signal.SIGINT)
    return result

Path.replace = interrupt
""")
            for boundary, recovery, replay in (
                ("before sender.pending", "send", None),
                ("after sender.pending", "retry", "Accepted"),
                ("before sender.accepted", "retry", "Duplicate"),
                ("after sender.accepted", "retry", "Duplicate"),
            ):
                with self.subTest(boundary=boundary):
                    self.env.update(PYTHONPATH=str(self.root), INTERRUPT_AT=boundary)
                    result = self.command("send", "sample")
                    del self.env["PYTHONPATH"]
                    self.assertNotEqual(result.returncode, 0)
                    output = result.stdout + result.stderr
                    self.assert_sender_output_private(output)
                    if replay:
                        self.assertTrue(replay in self.command("retry", "sample").stdout)
                    self.assert_recovery_command(output, recovery)

    def test_rejected_sender_cleanup(self):
        with self.start("sample", "--scenario", "populated"):
            self.assertTrue("Accepted" in self.command("send", "sample").stdout)
            (self.root / "sitecustomize.py").write_text("""
from pathlib import Path
import json
import os
import signal
import uuid

load = json.load
unlink = Path.unlink

def unknown_model(*args, **kwargs):
    data = load(*args, **kwargs)
    if isinstance(data, dict) and "models" in data:
        for model in data["models"]:
            model["id"] = str(uuid.uuid4())
    return data

def interrupt(path, *args, **kwargs):
    if path.name != "sender.pending":
        return unlink(path, *args, **kwargs)
    if os.environ["CLEANUP"] == "failure":
        raise PermissionError("private diagnostic")
    if os.environ["CLEANUP"] == "before":
        signal.raise_signal(signal.SIGINT)
    unlink(path, *args, **kwargs)
    signal.raise_signal(signal.SIGINT)

json.load = unknown_model
Path.unlink = interrupt
""")
            for boundary in ("after", "before", "failure"):
                with self.subTest(boundary=boundary):
                    self.env.update(PYTHONPATH=str(self.root), CLEANUP=boundary)
                    result = self.command("send", "sample")
                    del self.env["PYTHONPATH"]
                    self.assertNotEqual(result.returncode, 0)
                    output = result.stdout + result.stderr
                    self.assert_sender_output_private(output)
                    self.assertFalse("private diagnostic" in output)
                    self.assertTrue("Rejected" in output, "Missing rejection guidance")
                    if boundary == "after":
                        self.assertFalse("./trial retry" in output)
                    else:
                        self.assert_recovery_command(output, "retry")
                        self.assertTrue("Rejected" in self.command("retry", "sample").stderr)
                    self.assertTrue("Duplicate" in self.command("retry", "sample").stdout)

    def test_interrupted_acceptance_output(self):
        with self.start("sample", "--scenario", "populated"):
            with open("/dev/full", "wb") as full:
                result = subprocess.run(
                    ["./trial", "send", "sample"], cwd=self.root, env=self.env,
                    stdout=full, stderr=subprocess.PIPE, text=True, timeout=10,
                )
            self.assertNotEqual(result.returncode, 0)
            self.assert_recovery_command(result.stderr, "retry")
            self.assert_sender_output_private(result.stderr)
            self.assertTrue("Duplicate" in self.command("retry", "sample").stdout)

    def test_sender_cannot_use_recreated_trial(self):
        (self.root / "sitecustomize.py").write_text("""
import fcntl
import os
import stat

flock = fcntl.flock
def pause(directory, operation):
    if operation & fcntl.LOCK_EX and stat.S_ISDIR(os.fstat(directory).st_mode):
        print("opened", flush=True)
        input()
    return flock(directory, operation)
fcntl.flock = pause
""")
        (self.root / "storage/app/trials/sample").mkdir(parents=True)
        with subprocess.Popen(
            ["./trial", "send", "sample"], cwd=self.root,
            env=dict(self.env, PYTHONPATH=str(self.root)), stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        ) as sender:
            self.assertTrue(select.select([sender.stdout], [], [], 10)[0])
            self.assertTrue(sender.stdout.readline() == "opened\n")
            self.assertEqual(self.command("retire", "sample").returncode, 0)
            with self.start("sample", "--scenario", "populated"):
                output, error = sender.communicate("\n", timeout=10)
                self.assert_sender_output_private(output + error)
                self.assertNotEqual(sender.returncode, 0)
                self.assertTrue("Try again" in error)
                self.assertTrue("Nothing to retry" in self.command("retry", "sample").stderr)

    def analytics_totals(self, url):
        def props(path):
            html, _ = self.get(url, path=path)
            page = html.split('type="application/json">', 1)[1].split("</script>", 1)[0]
            return json.loads(page)["props"]

        controls = props("/")["controls"]
        control, = controls
        self.assertEqual(control["name"], "Evening lighting")
        rows = props(f"/controls/{control['id']}/evidence")["rows"]
        self.assertTrue(any(row["model"] == "Timer" and row["modelArchived"] for row in rows))
        self.assertTrue(any(row["variant"] == "Exact" and row["variantArchived"] for row in rows))
        return {(row["model"], row["condition"], row["variant"]):
                tuple(int(row[field]) for field in ("acceptableMs", "unacceptableMs", "toAcceptable", "toUnacceptable"))
                for row in rows}

    def test_analytics_trial(self):
        with self.start("analytics", "--scenario", "analytics") as (url, guide):
            self.assert_sender_output_private(guide)
            expected = {
                ("Sunset", "All", "±5 minutes"): (84000, 16000, 1, 1),
                ("Fixed time", "All", "±5 minutes"): (62000, 38000, 1, 1),
                ("Sunset", "All", "±30 minutes"): (91000, 9000, 1, 1),
                ("Fixed time", "All", "±30 minutes"): (96000, 4000, 1, 1),
                ("Fixed time", "Weekday", "±5 minutes"): (70000, 30000, 1, 1),
                ("Sunset", "Weekday", "±30 minutes"): (40000, 10000, 0, 0),
                ("Sunset", "All", "Exact"): (30000, 70000, 1, 1),
            }
            for window in ("±5 minutes", "±30 minutes"):
                expected["Timer", "All", window] = (80000, 20000, 1, 1)
                for model in ("Sunset", "Fixed time"):
                    expected[model, "Weekend", window] = (50000, 50000, 1, 1)
            self.assertTrue(self.analytics_totals(url) == expected, "Unexpected analytics evidence")

    def test_analytics_trial_submission_restart_and_reset(self):
        def sender(action, expected):
            result = self.command(action, "sample")
            self.assert_sender_output_private(result.stdout + result.stderr)
            self.assertTrue(expected in result.stdout + result.stderr, "Missing analytics sender guidance")

        with self.start("other", "--scenario", "analytics") as (other, _):
            original = self.analytics_totals(other)
            with self.start("sample", "--scenario", "analytics") as (url, guide):
                sender("send", "Accepted")
                self.assert_sender_output_private(guide)
                self.assertTrue("./trial send sample" in guide)
                updated = original.copy()
                updated["Sunset", "All", "±5 minutes"] = (114000, 21000, 3, 2)
                self.assertTrue(self.analytics_totals(url) == updated)
            with self.start("sample") as (url, _):
                sender("retry", "Duplicate")
                self.assertTrue(self.analytics_totals(url) == updated)
            self.assertTrue(self.analytics_totals(other) == original)
            self.assertEqual(self.command("reset", "sample").returncode, 0)
            with self.start("sample") as (url, _):
                sender("retry", "Nothing to retry")
                self.assertTrue(self.analytics_totals(url) == original)
            self.assertTrue(self.analytics_totals(other) == original)

    def test_evidence_sender(self):
        def check(action, expected, name="sample", success=True):
            result = self.command(action, name)
            output = result.stdout + result.stderr
            self.assert_sender_output_private(output)
            self.assertEqual(result.returncode == 0, success)
            self.assertTrue(expected in output, "Missing sender guidance")

        with self.start("sample", "--scenario", "populated"):
            check("send", "Accepted")
            check("retry", "Duplicate")
            with self.start("other", "--scenario", "populated"):
                check("retry", "Nothing to retry", "other", False)
        check("retry", "./trial start sample, then run ./trial retry sample", success=False)
        with self.start("sample"):
            check("retry", "Duplicate")
        self.assertEqual(self.command("reset", "sample").returncode, 0)
        with self.start("sample"):
            check("retry", "Nothing to retry", success=False)

    def test_discovery_requires_running_populated_trial(self):
        with self.start("blank", "--scenario", "empty"):
            for name in ("missing", "blank"):
                result = self.command("discover", name)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(f"./trial start {name} --scenario populated", result.stderr)

    def test_discovery_rejected_credential_is_private(self):
        with self.start("sample", "--scenario", "populated"):
            self.assertEqual(self.command("send", "sample").returncode, 0)
        app = self.root / test_setup.APP
        app.rename(self.root / "app")
        app.write_text(f'''#!/bin/sh
if [ "$1" = serve ]; then
    export ANALYTICS_API_TOKEN=synthetic-replacement-for-refused-credential
fi
exec "{self.root}/app" "$@"
''')
        app.chmod(0o755)
        with self.start("sample", "--scenario", "populated") as (url, guide):
            result = self.command("discover", "sample", input="")
            self.assertNotEqual(result.returncode, 0)
            self.assertTrue("401" in result.stderr and "Restart" in result.stderr)
            retry = self.command("retry", "sample")
            self.assertNotEqual(retry.returncode, 0)
            self.assertTrue("401" in retry.stderr and "./trial retry sample" in retry.stderr)
            output = guide + self.get(url)[0] + result.stdout + result.stderr + retry.stdout + retry.stderr
            pattern = r"(?i)authorization|bearer|[0-9a-f]{64}|synthetic-replacement|unauthorized"
            self.assertTrue(re.search(pattern, output) is None, "Private discovery output detected")

    def test_discovery_reports_missing_rename_and_stopped_trial(self):
        with self.start("sample", "--scenario", "populated"):
            result = self.command("discover", "sample", input="\n")
            self.assertNotEqual(result.returncode, 0)
            self.assertTrue("Save Clock" in result.stderr)
            result = self.command("discover", "sample", input="")
            self.assertNotEqual(result.returncode, 0)
            self.assertTrue("press Enter" in result.stderr)
        result = self.command("discover", "sample")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("./trial start sample", result.stderr)

    def test_discovery_prompt_timeout(self):
        with subprocess.Popen(["sh", "-c", "echo changed; exec sleep 2"], stdout=subprocess.PIPE,
                              text=True) as command:
            try:
                with self.assertRaisesRegex(AssertionError, "prompt"):
                    self.read_prompt(command, timeout=0.1)
            finally:
                command.kill()

    def read_prompt(self, command, timeout=10, marker=b"press Enter"):
        deadline = time.monotonic() + timeout
        output = bytearray()
        while marker not in output:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([command.stdout], [], [], remaining)[0]:
                self.fail("Timed out waiting for discovery prompt")
            chunk = os.read(command.stdout.fileno(), 4096)
            if not chunk:
                self.fail("Discovery exited before prompt")
            output.extend(chunk)
        return output.decode()

    def test_discovery_existing_clock(self):
        with self.start("sample", "--scenario", "populated") as (url, _):
            self.assertEqual(browser.journey(url.geturl(), "375", "", "existing-clock"), 0)
            result = self.command("discover", "sample", input="")
            self.assertNotEqual(result.returncode, 0)
            self.assertTrue("no Clock" in result.stderr and "press Enter" not in result.stdout)

    def test_discovery_lowercase_rename(self):
        self.check_browser_rename("lowercase", "clock")

    def test_discovery_follows_browser_rename(self):
        self.check_browser_rename("populated", "Clock")

    def check_browser_rename(self, scenario, replacement):
        with self.start("sample", "--scenario", "populated") as (url, guide):
            with subprocess.Popen(
                ["./trial", "discover", "sample"], cwd=self.root, env=self.env,
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
            ) as command:
                try:
                    before = self.read_prompt(command)
                    self.assertTrue(all(label in before for label in (
                        "Garden lights", "Hall fan", "Old lamp (archived)", "Sunset",
                        "Timer", "All", "Default", "Clock", "press Enter",
                    )))
                    identifier = re.search(r"Timer ([0-9a-f-]{36})", before)
                    self.assertIsNotNone(identifier)
                    self.assertEqual(browser.journey(url.geturl(), "375", "", scenario), 0)
                    after, errors = command.communicate("\n", timeout=10)
                    self.assertEqual(command.returncode, 0)
                    self.assertTrue(f"{replacement} {identifier[1]} (unchanged)" in after)
                    output = guide + before + after + errors
                    pattern = r"(?i)authorization|bearer|[0-9a-f]{64}"
                    self.assertTrue(re.search(pattern, output) is None, "Private discovery output detected")
                finally:
                    if command.poll() is None:
                        command.kill()

    def test_populated_trial_retries_failed_marker_write_without_duplicate_examples(self):
        (self.root / "sitecustomize.py").write_text("""
from pathlib import Path

touch = Path.touch

def fail_marker(path, *args, **kwargs):
    if path.name == "initialized":
        raise OSError("private marker failure")
    return touch(path, *args, **kwargs)

Path.touch = fail_marker
""")
        self.env["PYTHONPATH"] = str(self.root)
        result = self.command("start", "sample", "--scenario", "populated")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Trial populate failed (check trial migrations and storage)", result.stderr)
        self.assertNotIn("private marker failure", result.stdout + result.stderr)
        self.assertNotIn("./setup", result.stderr)

        del self.env["PYTHONPATH"]
        with self.start("sample") as (url, _):
            html, _ = self.get(url)
            for name in ("Garden lights", "Hall fan", "Old lamp"):
                self.assertEqual(html.count(name), 1, name)

    def test_populated_scenario_is_isolated(self):
        with self.start("blank", "--scenario", "empty") as (blank, _):
            with self.start("sample", "--scenario", "populated") as (url, _):
                self.assertIn("Garden lights", self.get(url)[0])
                self.assertNotIn("Garden lights", self.get(blank)[0])
                for width in ("1280", "375"):
                    for target, scenario in [(blank, "empty"), (url, "populated")]:
                        self.assertEqual(browser.journey(target.geturl(), width, "", scenario), 0)
            with self.start("sample") as (url, _):
                self.assertEqual(browser.journey(url.geturl(), "375", "", "saved"), 0)
            self.assertNotEqual(self.command("start", "sample", "--scenario", "empty").returncode, 0)
            self.assertEqual(self.command("reset", "sample").returncode, 0)
            with self.start("sample") as (url, _):
                self.assertEqual(browser.journey(url.geturl(), "1280", "", "populated"), 0)
            self.assertEqual(self.command("retire", "sample").returncode, 0)
            self.assertIn("Test fan", self.get(blank)[0])
        with self.start("blank") as (url, _):
            self.assertIn("Test fan", self.get(url)[0])
        self.assertEqual(self.command("reset", "blank").returncode, 0)
        with self.start("blank") as (url, _):
            self.assertEqual(browser.journey(url.geturl(), "1280", "", "empty"), 0)
        self.assertEqual(self.command("retire", "blank").returncode, 0)

    def test_identifiable_trial(self):
        with self.start("alpha") as (url, guide):
            html, _ = self.get(url)
            self.assertIn("Synthetic trial alpha", guide)
            self.assertIn("Synthetic lighting comparison", guide)
            self.assertIn("±30 min", guide)
            self.assertIn("Fixed time leads", guide)
            self.assertIn("<aside", html)
            self.assertIn("Synthetic trial alpha", html)
            self.assertIn("Evening lighting", html)
            self.assertIn("Sunset", html)

    def command(self, *args, input=None):
        return subprocess.run(["./trial", *args], cwd=self.root, env=self.env,
                              text=True, capture_output=True, timeout=10, input=input)

    def test_escaping_ancestor_does_not_touch_other_trials(self):
        other = self.root.parent / (self.root.name + "-other")
        self.addCleanup(shutil.rmtree, other)
        marker = other / "trials/alpha/marker"
        marker.parent.mkdir(parents=True)
        marker.touch()
        app = self.root / "storage/app"
        app.parent.mkdir(exist_ok=True)
        if app.exists():
            shutil.rmtree(app)
        app.symlink_to(other)
        for action in ("retire", "reset", "start"):
            result = self.command(action, "alpha")
            self.assertIn("symbolic links", result.stderr)
            self.assertTrue(marker.exists())
            self.assertFalse((other / "trial-alpha.lock").exists())

    def test_trial_asset_destination_cannot_redirect_copy(self):
        other = self.root / "other"
        marker = other / "build/marker"
        marker.parent.mkdir(parents=True)
        marker.touch()
        trial = self.root / "storage/app/trials/alpha"
        trial.mkdir(parents=True)
        (trial / "public").symlink_to(other)
        (self.root / test_setup.APP).write_text("#!/bin/sh\nexit 1\n")
        result = self.command("start", "alpha")
        self.assertIn("symbolic links", result.stderr)
        self.assertTrue(marker.exists())

    def test_private_preparation_failure(self):
        (self.root / "cargo").write_text("#!/bin/sh\necho Synthetic-private >&2\nexit 1\n")
        result = self.command("start", "alpha")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Trial build failed", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertNotIn("Synthetic-private", result.stderr)

    def test_asset_copy_failure_is_private(self):
        (self.root / "public/build/synthetic-private").symlink_to("missing")
        result = self.command("start", "alpha")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Trial storage", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertNotIn("synthetic-private", result.stderr)

    def test_missing_assets_preserve_existing_trial_build(self):
        with self.start("alpha") as (url, _):
            self.get(url)
        build = self.root / "storage/app/trials/alpha/public/build"
        marker = build / "synthetic"
        marker.touch()
        shutil.rmtree(self.root / "public/build")
        result = self.command("start", "alpha")
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Traceback", result.stderr)
        self.assertIn("./setup", result.stderr)
        self.assertTrue(marker.exists())

    def test_startup_failures_report_stage_without_child_output(self):
        for stage, hint in (("key:generate", "permissions"), ("migrate", "SQLite"), ("serve", "port")):
            with self.subTest(stage=stage):
                (self.root / test_setup.APP).write_text(f"""#!/bin/sh
echo synthetic-private-output
echo synthetic-private-error >&2
if [ "$1" = "{stage}" ]; then exit 42; fi
exit 0
""")
                result = self.command("start", "alpha")
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("synthetic-private", result.stdout + result.stderr)
                self.assertNotIn("Traceback", result.stderr)
                self.assertIn(stage, result.stderr)
                self.assertIn("status 42", result.stderr)
                self.assertIn("storage/app/trials/alpha", result.stderr)
                self.assertIn(hint, result.stderr)

    def test_retry_after_interrupted_key_generation_preserves_the_new_key(self):
        env = self.root / "storage/app/trials/alpha/.env"
        env.parent.mkdir(parents=True)
        env.touch()
        with self.start("alpha") as (url, _):
            self.get(url)
            generated = env.read_bytes()
            self.assertTrue(generated.startswith(b"APP_KEY=base64:"))
        with self.start("alpha") as (url, _):
            self.get(url)
            self.assertTrue(env.read_bytes() == generated)

    def test_restart_reset_and_retirement_are_scoped(self):
        development = self.root / "development.sqlite"
        development.touch()
        self.env.update(DB_WRITE_URL=f"sqlite://{development}", APP_BASE_PATH=str(self.root))
        with self.start("beta", "--model", "fixed") as (other, _):
            with self.start("alpha", "--model", "fixed") as (url, _):
                self.assertNotEqual(url.hostname, other.hostname)
                self.assertIn("Fixed time", self.get(url)[0])
                for action in ("retire", "reset"):
                    self.assertNotEqual(self.command(action, "alpha").returncode, 0)
            with test_sqlite.disposable_database(self.root / test_setup.APP):
                pass
            with self.start("alpha") as (url, _):
                self.assertIn("Fixed time", self.get(url)[0])
            self.assertEqual(self.command("reset", "alpha").returncode, 0)
            with self.start("alpha") as (reset_url, _):
                self.assertEqual(reset_url, url)
                self.assertIn("Sunset", self.get(reset_url)[0])
            self.assertEqual(self.command("retire", "alpha").returncode, 0)
            self.assertNotEqual(self.command("retire", "alpha").returncode, 0)
            self.assertIn("Fixed time", self.get(other)[0])
        self.assertEqual(development.stat().st_size, 0)

    def test_restart_reuses_the_last_available_url(self):
        with self.start("alpha") as (original, _):
            self.get(original)
        with self.start("alpha") as (restart, _):
            self.assertEqual(restart, original)
        with socket.create_server((original.hostname, original.port)):
            with self.start("alpha") as (fallback, _):
                self.assertNotEqual(fallback.port, original.port)
                self.assertIn("Synthetic trial alpha", self.get(fallback)[0])
        with self.start("alpha") as (restart, _):
            self.assertEqual(restart, fallback)

    def test_protected_proxy_opt_in(self):
        for invalid in ("http://trial.invalid", "https://user@trial.invalid", "https://trial.invalid/path"):
            self.assertNotEqual(self.command("start", "alpha", "--protected-origin", invalid).returncode, 0)
        origin = "https://trial.invalid"
        with self.start("alpha", "--protected-origin", origin) as (backend, guide):
            self.assertIn(origin, guide)
            self.assertIn(f"./trial start alpha --protected-origin {origin} --model fixed", guide)
            self.assertIn(f"./trial reset alpha then ./trial start alpha --protected-origin {origin} for Sunset", guide)
            cookies = self.get(backend, {"Host": "trial.invalid"})[1].get_all("Set-Cookie")
            self.assertTrue(all("secure" in cookie.lower() for cookie in cookies))
        with self.start("alpha") as (url, guide):
            self.assertNotIn(origin, guide)
            self.assertNotIn("--protected-origin", guide)
            self.assertFalse(any("secure" in cookie.lower() for cookie in self.get(url)[1].get_all("Set-Cookie")))
