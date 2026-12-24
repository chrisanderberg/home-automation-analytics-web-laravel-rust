from contextlib import closing, contextmanager, suppress
from http.client import HTTPConnection
import ipaddress
import os
from pathlib import Path
import select
import shutil
import signal
import socket
import sqlite3
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch
from urllib.parse import quote, urlsplit

import test_setup


def hmr_environment():
    # Laravel rejects even CI=false. Only disposable HMR servers need a local environment.
    env = os.environ.copy()
    env.pop("CI", None)
    return env


@contextmanager
def shutdown_groups(process):
    groups = subprocess.check_output(["ps", "--ppid", str(process.pid), "-o", "pgid="],
                                     text=True, timeout=5)
    try:
        yield
    finally:
        for group in groups.split():
            with suppress(ProcessLookupError):
                os.killpg(int(group), signal.SIGKILL)


class Development(unittest.TestCase):
    def checkout(self):
        fixture = test_setup.Setup()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        fixture.built_checkout()
        self.assertEqual(fixture.run_setup().returncode, 0)
        root = fixture.root
        (root / test_setup.APP).rename(root / "app")
        fixture.command(test_setup.APP, 'if [ "$1" = queue:work ]; then echo $$ > worker; fi\nexec ./app "$@"')
        for name in ("dev", "package.json", "vite.config.ts", "tsconfig.json"):
            shutil.copy(test_setup.ROOT / name, root)
        for name in ("js", "css"):
            shutil.copytree(test_setup.ROOT / "resources" / name, root / "resources" / name)
        (root / "node_modules").symlink_to(test_setup.ROOT / "node_modules")
        return root

    def nested_checkout(self, ancestor):
        parent = tempfile.TemporaryDirectory()
        self.addCleanup(parent.cleanup)
        nested = Path(parent.name) / ancestor
        nested.mkdir(parents=True)
        with patch.object(tempfile, "tempdir", str(nested)):
            return self.checkout()

    def launch(self, root, stderr=None):
        process = subprocess.Popen(
            ["./dev"], cwd=root, stdout=subprocess.PIPE, stderr=stderr, text=True, start_new_session=True,
            env=dict(hmr_environment(), PATH=f"{root}:{os.environ['PATH']}"),
        )
        self.addCleanup(self.stop, process)
        return process

    def stop(self, process, timeout=10):
        try:
            process.terminate()
            process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            # ./dev starts Vite, the app and the worker in separate sessions.
            process.send_signal(signal.SIGSTOP)
            if process.returncode is not None:
                return
            try:
                rows = subprocess.check_output(["ps", "-A", "-o", "ppid=,pid=,pgid="], text=True, timeout=5)
                for row in rows.splitlines():
                    parent, pid, group = map(int, row.split())
                    if parent == process.pid and pid == group:
                        with suppress(ProcessLookupError):
                            os.killpg(group, signal.SIGKILL)
            finally:
                with suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGKILL)
                process.wait()
        finally:
            process.stdout.close()
            if process.stderr:
                process.stderr.close()

    def read_number(self, path):
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if path.exists() and (value := path.read_text().strip()):
                return int(value)
            time.sleep(0.05)
        self.fail(f"Missing number in {path.name}")

    def ready(self, process):
        self.assertTrue(select.select([process.stdout], [], [], 30)[0])
        app, vite = process.stdout.readline().split()
        for url in (app, vite):
            self.assertTrue(ipaddress.ip_address(urlsplit(url).hostname).is_loopback)
        return app, vite

    def assert_port_released(self, address):
        deadline = time.monotonic() + 1
        while True:
            try:
                with socket.create_server(address):
                    break
            except OSError:
                if time.monotonic() >= deadline:
                    raise
                time.sleep(0.05)

    def get(self, url):
        parsed = urlsplit(url)
        connection = HTTPConnection(parsed.netloc, timeout=10)
        try:
            connection.request("GET", parsed.path or "/")
            response = connection.getresponse()
            self.assertEqual(response.status, 200)
            return response.read().decode(), response.headers
        finally:
            connection.close()

    def test_development_ignores_inherited_trial_banner(self):
        root = self.checkout()
        banner = "Synthetic trial inherited"
        with patch.dict(os.environ, HAA_TRIAL=banner):
            app, _ = self.ready(self.launch(root))
        html, _ = self.get(app)
        self.assertFalse(banner in html, "Development shared the inherited trial banner")
        self.assertFalse("<aside" in html, "Development rendered a trial banner")

    def test_interruption_during_launch_reaps_detached_child(self):
        root = self.checkout()
        (root / "node_modules").unlink()
        vp = root / "node_modules/.bin/vp"
        vp.parent.mkdir(parents=True)
        vp.write_text("""#!/usr/bin/env python3
import signal, socket, time
from pathlib import Path
with socket.create_server(("127.0.0.1", 0)) as listener:
    Path("listening").write_text(str(listener.getsockname()[1]))
    time.sleep(20)
""")
        vp.chmod(0o755)
        test_setup.interrupt_launch(root, "dev", signal.SIGTERM)
        with patch.dict(os.environ, PYTHONPATH=str(root)):
            process = self.launch(root)
        try:
            self.assertEqual(process.wait(timeout=10), 0)
            with socket.create_server(("127.0.0.1", self.read_number(root / "listening"))):
                pass
        finally:
            if (root / "group").exists():
                with suppress(ProcessLookupError):
                    os.killpg(self.read_number(root / "group"), signal.SIGKILL)

    def test_reports_vite_failure_by_name(self):
        root = self.checkout()
        (root / "node_modules").unlink()
        vp = root / "node_modules/.bin/vp"
        vp.parent.mkdir(parents=True)
        vp.write_text("#!/bin/sh\nexit 17\n")
        vp.chmod(0o755)
        process = self.launch(root, stderr=subprocess.PIPE)
        _, stderr = process.communicate(timeout=15)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn("Vite stopped with status 17", stderr)

    def test_local_app_uses_live_assets(self):
        root = self.checkout()
        app, vite = self.ready(self.launch(root))
        self.assertNotEqual(urlsplit(app).port, urlsplit(vite).port)
        asset = vite + "/resources/js/app.tsx"
        self.assertIn(asset, self.get(app)[0])
        self.assertTrue(self.get(asset)[0])
        connection = HTTPConnection(urlsplit(vite).netloc, timeout=10)
        try:
            connection.request("GET", "/@vite/client", headers={"Origin": app})
            self.assertEqual(connection.getresponse().getheader("Access-Control-Allow-Origin"), app)
        finally:
            connection.close()

    def test_simultaneous_checkouts_and_independent_shutdown(self):
        first, second = self.nested_checkout("storage"), self.nested_checkout("work[1]/target")
        one, two = self.launch(first), self.launch(second)
        app1, vite1 = self.ready(one)
        app2, vite2 = self.ready(two)
        self.assertEqual(len({urlsplit(url).port for url in (app1, app2, vite1, vite2)}), 4)
        self.assertNotEqual(urlsplit(app1).hostname, urlsplit(app2).hostname)
        def cookies(url):
            return {value.split("=")[0] for value in self.get(url)[1].get_all("Set-Cookie")}
        self.assertTrue(cookies(app1) - cookies(app2))
        self.assertTrue(cookies(app2) - cookies(app1))
        for root, vite in [(first, vite1), (second, vite2)]:
            marker = root.name
            path = root / "resources/js/app.tsx"
            asset = vite + "/resources/js/app.tsx"
            self.assertNotIn(marker, self.get(asset)[0])
            with path.open("a") as source:
                source.write(f'\nconsole.info("{marker}");\n')
            deadline = time.monotonic() + 5
            while marker not in self.get(asset)[0]:
                self.assertLess(time.monotonic(), deadline)
                time.sleep(0.1)
        first_worker = self.read_number(first / "worker")
        with shutdown_groups(one):
            one.send_signal(signal.SIGHUP)
            self.assertEqual(one.wait(timeout=10), 0)
            with self.assertRaises(ProcessLookupError):
                os.kill(first_worker, 0)
            os.kill(self.read_number(second / "worker"), 0)
            for url in (app1, vite1):
                with self.assertRaises(ConnectionRefusedError):
                    self.get(url)
            self.assertIn(vite2, self.get(app2)[0])
            self.assertIn(second.name, self.get(vite2 + "/resources/js/app.tsx")[0])

    def test_shutdown_releases_listener_after_launcher_exits(self):
        root = self.checkout()
        (root / test_setup.APP).write_text("""#!/bin/sh
if [ "$1" = queue:work ]; then
    python3 -c '
from pathlib import Path
import signal, socket, time
signal.signal(signal.SIGTERM, lambda *_: Path("stopping").write_text("1"))
with socket.create_server(("127.0.0.1", 0)) as listener:
    Path("listener").write_text(str(listener.getsockname()[1]))
    time.sleep(15)
' &
    wait
else
    exec ./app "$@"
fi
""")
        process = self.launch(root)
        self.ready(process)
        address = ("127.0.0.1", self.read_number(root / "listener"))
        with shutdown_groups(process):
            process.send_signal(signal.SIGINT)
            self.read_number(root / "stopping")
            process.send_signal(signal.SIGINT)
            self.stop(process)
            self.assertEqual(process.returncode, 0)
            self.assert_port_released(address)

    def test_stalled_shutdown_releases_only_its_own_servers(self):
        root = self.checkout()
        stalled = self.launch(root)
        urls = self.ready(stalled)
        worker = self.read_number(root / "worker")
        other = self.ready(self.launch(self.checkout()))
        with shutdown_groups(stalled):
            stalled.send_signal(signal.SIGSTOP)
            try:
                self.stop(stalled, timeout=0.2)
            finally:
                stalled.send_signal(signal.SIGCONT)
            self.assertTrue(stalled.stdout.closed)
            self.stop(stalled)
            deadline = time.monotonic() + 5
            while True:
                try:
                    os.kill(worker, 0)
                except ProcessLookupError:
                    break
                self.assertLess(time.monotonic(), deadline)
                time.sleep(0.05)
            for url in urls:
                endpoint = urlsplit(url)
                self.assert_port_released((endpoint.hostname, endpoint.port))
            self.assertIn(other[1], self.get(other[0])[0])
            self.assertTrue(self.get(other[1] + "/resources/js/app.tsx")[0])

    def test_restart_reuses_free_ports_and_recovers_occupied_ones(self):
        root = self.checkout()
        first = self.launch(root)
        urls = self.ready(first)
        self.stop(first)
        again = self.launch(root)
        self.assertEqual(self.ready(again), urls)
        self.stop(again)
        saved = root / "storage/app/dev.ports"
        previous = root / "previous"
        os.link(saved, previous)
        original = previous.read_text()
        with socket.socket() as occupied:
            occupied.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            web = urlsplit(urls[0])
            occupied.bind((web.hostname, web.port))
            occupied.listen()
            app, vite = self.ready(self.launch(root))
            self.assertNotEqual(app, urls[0])
            self.assertEqual(vite, urls[1])
            self.assertEqual(previous.read_text(), original)
            self.assertNotEqual(saved.read_text(), original)
            self.assertIn(vite, self.get(app)[0])

    def test_vite_serves_nested_source_directories(self):
        root = self.checkout()
        for name in ("storage", "target"):
            directory = root / "resources/js/features" / name
            directory.mkdir(parents=True)
            (directory / "index.ts").write_text('export const value = "synthetic";')
        _, vite = self.ready(self.launch(root))
        for name in ("storage", "target"):
            with self.subTest(name=name):
                asset = f"{vite}/resources/js/features/{name}/index.ts"
                self.assertIn("synthetic", self.get(asset)[0])

    def test_vite_watcher_ignores_only_root_private_directories(self):
        root = self.nested_checkout("work[1]/app (copy)")
        (root / "resources/js/storage").mkdir()
        subprocess.run(["node", "--input-type=module", "-e", """
import {createServer} from 'vite';
import {setTimeout as delay} from 'node:timers/promises';
import assert from 'node:assert/strict';
const server = await createServer({server: {middlewareMode: true}});
try {
    while (!server.watcher.getWatched()[process.cwd() + '/resources/js/storage']) await delay(50);
    const watched = server.watcher.getWatched();
    assert.ok(watched[process.cwd() + '/resources/js/storage']);
    for (const name of ['storage', 'target']) {
        assert.ok(!watched[process.cwd() + '/' + name], name);
    }
} finally {
    await server.close();
}
"""], cwd=root, env=hmr_environment(), timeout=15, check=True)

    def test_vite_does_not_serve_private_files(self):
        root = self.nested_checkout("storage/target/[worktrees]")
        _, vite = self.ready(self.launch(root))
        for path in ("storage/app/synthetic.txt", "target/synthetic.txt", ".env.synthetic"):
            (root / path).write_text("synthetic-private-marker")
            for request in ("/" + path, "/" + path + "?raw", "/@fs/" + quote(str(root / path))):
                with self.subTest(request=request):
                    connection = HTTPConnection(urlsplit(vite).netloc, timeout=10)
                    try:
                        connection.request("GET", request)
                        response = connection.getresponse()
                        self.assertIn(response.status, (403, 404))
                        self.assertNotIn(b"synthetic-private-marker", response.read())
                    finally:
                        connection.close()

    def test_environment_cannot_redirect_setup_or_development_writes(self):
        with tempfile.TemporaryDirectory() as directory:
            trial = Path(directory) / "trial.sqlite"
            with closing(sqlite3.connect(trial)) as db:
                db.execute("CREATE TABLE synthetic (id INTEGER)")
            before = trial.read_bytes()
            with patch.dict(os.environ, APP_KEY="invalid-inherited-key",
                            DATABASE_URL=f"sqlite://{trial}?mode=rwc", DB_WRITE_URL=f"sqlite://{trial}?mode=rwc"):
                root = self.checkout()
                self.assertEqual(trial.read_bytes(), before)
                self.ready(self.launch(root))
                self.assertEqual(trial.read_bytes(), before)

    def test_inherited_base_path_cannot_redirect_writes_to_another_checkout(self):
        other = self.checkout()
        database = other / "storage/app/database.sqlite"
        before = database.read_bytes()
        with patch.dict(os.environ, APP_BASE_PATH=str(other)):
            root = self.checkout()
            self.assertEqual(database.read_bytes(), before)
            self.ready(self.launch(root))
            self.assertEqual(database.read_bytes(), before)

    def test_startup_collision_retries_then_stops_after_three_attempts(self):
        for failures in (1, 3):
            with self.subTest(failures=failures):
                root = self.checkout()
                (root / test_setup.APP).write_text(f"""#!/bin/sh
if [ "$1" = serve ]; then
    echo "$5" >> attempts
    if [ "$(wc -l < attempts)" -le {failures} ]; then
        python3 -c 'import socket,sys,time
s = socket.socket()
s.bind((sys.argv[1], int(sys.argv[2])))
s.listen()
open("bound", "w").close()
time.sleep(10)' "$3" "$5" &
        while ! [ -f bound ]; do sleep 0.01; done
        rm bound
        exit 1
    fi
fi
exec ./app "$@"
""")
                process = self.launch(root)
                if failures == 1:
                    app, vite = self.ready(process)
                    self.assertIn(vite, self.get(app)[0])
                else:
                    self.assertNotEqual(process.wait(timeout=10), 0)
                attempts = (root / "attempts").read_text().splitlines()
                self.assertEqual(len(attempts), min(failures + 1, 3))
                self.assertEqual(len(set(attempts)), len(attempts))
