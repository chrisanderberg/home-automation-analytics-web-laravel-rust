"""Exercise production configuration with Compose v2 and the local ./setup build."""
import base64
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import secrets
import shutil
import socket
import sqlite3
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch
from urllib.parse import urlsplit

from lifecycle import check_private
from recovery import InterruptibleTest, defer_interrupts, run_suite
from tooling.application import ROOT, build_artifact


def compose(key, token=""):
    env = {name: os.environ[name] for name in ("PATH", "HOME", "DOCKER_CONFIG") if name in os.environ}
    env["HAA_APP_KEY"] = key
    env["ANALYTICS_API_TOKEN"] = token
    return subprocess.run(
        ["docker", "compose", "--env-file", "/dev/null", "-f", "compose.yaml",
         "config", "--format", "json"],
        cwd=ROOT, env=env,
        text=True, capture_output=True, timeout=15,
    )


class Deployment(InterruptibleTest):
    @classmethod
    def setUpClass(cls):
        cls.executable = build_artifact()["executable"]

    @defer_interrupts()
    def start(self, corrupt=False, key=None, token=""):
        key = key or "base64:" + base64.b64encode(os.urandom(32)).decode()
        app = json.loads(compose(key, token).stdout)["services"]["app"]
        self.health = app.get("healthcheck", {}).get("test")
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        (root / "app").symlink_to(self.executable)
        (root / "docker-entrypoint").symlink_to(ROOT / "docker-entrypoint")
        shutil.copytree(ROOT / "public/build", root / "public/build")
        (root / "resources").symlink_to(ROOT / "resources", target_is_directory=True)
        self.database = root / "storage/app/database.sqlite"
        self.database.parent.mkdir(parents=True)
        if corrupt:
            self.database.write_bytes(b"synthetic broken database")
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            self.port = str(sock.getsockname()[1])
        self.env = dict(app["environment"], SERVER_HOST="127.0.0.1", SERVER_PORT=self.port)
        return self.launch(root)

    @defer_interrupts()
    def launch(self, root):
        server = subprocess.Popen(
            ["./docker-entrypoint"], cwd=root, env=self.env,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        )
        self.addCleanup(self.stop, server)
        return server

    @defer_interrupts()
    def stop(self, server):
        if server.stdout.closed:
            return
        server.terminate()
        try:
            return server.communicate(timeout=5)[0]
        except subprocess.TimeoutExpired:
            server.kill()
            server.communicate()
            self.fail("Server failed to stop")

    def test_discovery_rotation(self):
        old, new = secrets.token_hex(32), secrets.token_hex(32)
        server = self.start(token=old)

        def listing(*tokens, status=200):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline:
                client = HTTPConnection("127.0.0.1", int(self.port), timeout=3)
                try:
                    client.putrequest("GET", "/api/v1/controls")
                    for token in tokens:
                        client.putheader("Authorization", f"Bearer {token}")
                    client.endheaders()
                    response = client.getresponse()
                    self.assertEqual(response.status, status)
                    if status == 401:
                        self.assertEqual(response.getheader("WWW-Authenticate"), "Bearer")
                    body = response.read()
                    check_private(body, [old.encode(), new.encode()])
                    return json.loads(body)
                except ConnectionRefusedError:
                    time.sleep(0.05)
                finally:
                    client.close()
            self.fail("Discovery server did not start")

        self.assertTrue(listing(old) == [])
        listing(old, old, status=401)
        listing(old, new, status=401)
        client = HTTPConnection("127.0.0.1", int(self.port), timeout=3)
        try:
            client.request("POST", "/controls", json.dumps({"name": "synthetic_control_marker"}),
                           {"Content-Type": "application/json", "Sec-Fetch-Site": "same-origin"})
            self.assertEqual(client.getresponse().status, 302)
        finally:
            client.close()
        before = listing(old)
        self.assertEqual(len(before), 1)
        self.check_discovery_during_write(old, before[0])
        markers = [old.encode(), new.encode(), b"synthetic_control_marker"]
        check_private(self.stop(server), markers)
        self.env.update(json.loads(compose(self.env["APP_KEY"], new).stdout)["services"]["app"]["environment"])
        self.env.update(SERVER_HOST="127.0.0.1", SERVER_PORT=self.port)
        server = self.launch(self.database.parents[2])
        listing(old, status=401)
        self.assertTrue(listing(new) == before)
        check_private(self.stop(server), markers)

    def check_discovery_during_write(self, token, control):
        headers = {"Authorization": f"Bearer {token}", "Content-Type": "application/json"}
        lookups = {
            "definitions": {"control_id": control["id"], "kind": "condition", "name": "All"},
            "experiments": {"name": control["name"]},
        }
        with sqlite3.connect(self.database) as writer:
            writer.execute("UPDATE controls SET archived = 1 WHERE id = ?", (control["id"],))
            for resource, body in lookups.items():
                with self.subTest(resource=resource):
                    client = HTTPConnection("127.0.0.1", int(self.port), timeout=3)
                    try:
                        client.request("POST", f"/api/v1/{resource}/lookup", json.dumps(body), headers)
                        response = client.getresponse()
                        self.assertEqual(response.status, 200)
                        result = json.loads(response.read())
                        if resource == "definitions":
                            self.assertIs(result["control_archived"], False)
                        else:
                            self.assertTrue(result["control"] == control)
                    finally:
                        client.close()
            writer.rollback()

    def test_malformed_key_stops_startup(self):
        server = self.start(key="synthetic-invalid")
        self.assertNotEqual(server.wait(timeout=10), 0)
        self.assertFalse(self.database.exists())

    def test_failed_migration_stops_startup(self):
        server = self.start(corrupt=True)
        self.assertEqual(server.wait(timeout=10), 1)

    def test_private_home_page_after_migration(self):
        server = self.start()
        deadline = time.monotonic() + 10
        while server.poll() is None and time.monotonic() < deadline:
            connection = HTTPConnection("127.0.0.1", int(self.port), timeout=3)
            try:
                connection.request("GET", "/?probe=synthetic_privacy_marker")
                response = connection.getresponse()
                self.assertEqual(response.status, 200)
                page = response.read()
                break
            except ConnectionRefusedError:
                time.sleep(0.05)
            finally:
                connection.close()
        else:
            self.fail("Production server did not start")
        self.assertIsNotNone(self.health)
        # Compose escapes dollar signs when rendering a reusable configuration.
        probe = [arg.replace("$$", "$") for arg in self.health[1:]]
        subprocess.run(probe, env=self.env, check=True, timeout=5)
        # Independent clients exercise the real SQLite writer lock outside test transactions.
        def create(path, name):
            client = HTTPConnection("127.0.0.1", int(self.port), timeout=5)
            try:
                client.request("POST", path, json.dumps({
                    "name": name, "description": "synthetic_description_marker",
                }), {"Content-Type": "application/json", "Accept": "application/json",
                     "Sec-Fetch-Site": "same-origin"})
                result = client.getresponse()
                self.check_server_output(result.read())
                return result.status, result.getheader("Location")
            finally:
                client.close()

        with ThreadPoolExecutor(max_workers=2) as clients:
            def compete(path, marker):
                responses = sorted(clients.map(create, [path, path], [marker, marker.upper()]))
                self.assertEqual([status for status, _ in responses], [302, 422])
                return responses[0][1]

            control = urlsplit(compete("/controls", "synthetic_control_marker")).path
            for group in ("models", "conditions", "variants"):
                compete(f"{control}/{group}", "synthetic_definition_marker")
        self.check_missing_definitions(control)
        output = self.stop(server)
        self.check_server_output(output)
        self.assertNotIn(b"fonts.bunny.net", page)
        self.assertIn(b"/build/", page)
        with sqlite3.connect(self.database) as db:
            self.assertGreater(db.execute("SELECT count(*) FROM migrations").fetchone()[0], 0)
        self.assertEqual(self.env["APP_ENV"], "production")
        self.assertEqual(self.env["APP_DEBUG"], "false")
        self.assertEqual(self.env["RUST_LOG"], "off")
        self.assertEqual(self.env["OTEL_SDK_DISABLED"], "true")

    def check_missing_definitions(self, control):
        # Simulate a control whose defaults were both removed, without a public fixture route.
        with sqlite3.connect(self.database) as db:
            db.execute("DELETE FROM conditions")
            db.execute("DELETE FROM evaluation_variants")
        for path in ("/", control):
            client = HTTPConnection("127.0.0.1", int(self.port), timeout=5)
            try:
                client.request("GET", path)
                result = client.getresponse()
                self.assertEqual(result.status, 200)
                payload = result.read().split(b'type="application/json">', 1)[1].split(b"</script>", 1)[0]
                props = json.loads(payload)["props"]
                state = props["controls"][0] if path == "/" else props
                self.assertEqual(state["status"], "Incomplete")
                self.assertEqual(state["missing"], ["condition", "evaluation variant"])
            finally:
                client.close()

    def check_server_output(self, output):
        check_private(output.lower(), [b"synthetic_privacy_marker", b"synthetic_control_marker",
                                       b"synthetic_description_marker", b"synthetic_definition_marker"])

    def test_disclosure_does_not_print_server_output(self):
        with self.assertRaises(AssertionError) as failure:
            self.check_server_output(b"synthetic_privacy_marker extra_diagnostic")
        self.assertNotIn("extra_diagnostic", str(failure.exception))

    def test_compose_preserves_plugin_paths_and_isolates_project_settings(self):
        with tempfile.TemporaryDirectory() as directory:
            docker = Path(directory) / "docker"
            docker.write_text(
                "#!/bin/sh\n"
                'test "$HOME" = /synthetic/home && test "$DOCKER_CONFIG" = /synthetic/config && '
                'test "$HAA_APP_KEY" = synthetic && test -z "$COMPOSE_FILE"\n'
            )
            docker.chmod(0o700)
            with patch.dict(
                os.environ, PATH=directory, HOME="/synthetic/home", DOCKER_CONFIG="/synthetic/config",
                COMPOSE_FILE="unrelated", HAA_APP_KEY="unrelated",
            ):
                self.assertEqual(compose("synthetic").returncode, 0)

    def test_single_private_installation_requires_key(self):
        self.assertNotEqual(compose("").returncode, 0)
        result = compose("synthetic")
        self.assertEqual(result.returncode, 0, result.stderr)
        services = json.loads(result.stdout)["services"]
        self.assertEqual(list(services), ["app"])
        app = services["app"]
        self.assertIsNone(app.get("command"))
        self.assertEqual(app.get("restart"), "unless-stopped")
        self.assertIsNone(app.get("entrypoint"))
        self.assertEqual(app["environment"]["APP_KEY"], "synthetic")
        self.assertGreater(int(app["user"].split(":")[0]), 0)
        port, = app["ports"]
        self.assertEqual(port["host_ip"], "127.0.0.1")
        volume, = app["volumes"]
        self.assertEqual(volume["type"], "volume")
        self.assertEqual(volume["target"], "/app/storage/app")


if __name__ == "__main__":
    run_suite("Deployment")
