"""Run Playwright against disposable SQLite and built assets."""
import argparse
import base64
from contextlib import contextmanager, ExitStack
import os
from pathlib import Path
import runpy
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time

from application import ROOT, build_artifact

launch_server = runpy.run_path(str(ROOT / "setup"))["launch_server"]


@contextmanager
def stage(name):
    try:
        yield
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, StopIteration):
        sys.exit(f"Browser {name} failed")


@contextmanager
def application(*, with_database=False, token=""):
    with stage("build"):
        app = build_artifact(stderr=subprocess.DEVNULL)["executable"]
    host = "127.0.0.1"
    with socket.socket() as sock:
        sock.bind((host, 0))
        port = sock.getsockname()[1]
    url = f"http://{host}:{port}/"
    env = dict(ANALYTICS_API_TOKEN=token, APP_ENV="testing", APP_DEBUG="false", APP_URL=url,
               APP_KEY="base64:" + base64.b64encode(os.urandom(32)).decode(),
               DB_CONNECTION="sqlite", DATABASE_URL="sqlite://test.sqlite?mode=rwc",
               OTEL_SDK_DISABLED="true")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        with stage("asset copy"):
            for folder in ("public/build", "resources/views"):
                shutil.copytree(ROOT / folder, root / folder)
        options = dict(cwd=root, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with stage("database migration"):
            if subprocess.run([app, "migrate"], timeout=30, **options).returncode:
                sys.exit("Browser database migration failed")
        with ExitStack() as stack:
            with stage("server startup"):
                server = launch_server(
                    stack, [app, "serve", "--host", host, "--port", str(port)], timeout=3, **options,
                )
            deadline = time.monotonic() + 15
            while server.poll() is None and time.monotonic() < deadline:
                with socket.socket() as probe:
                    if probe.connect_ex((host, port)) == 0:
                        break
                time.sleep(0.1)
            else:
                sys.exit("Browser application failed to start")
            yield (url, root / "test.sqlite") if with_database else url
            if server.poll() is not None:
                sys.exit("Browser application exited unexpectedly")


@stage("journey")
def journey(url, *args, token=""):
    with ExitStack() as stack:
        node = launch_server(
            stack, ["node", "tests/browser.ts", url, *args], timeout=3, cwd=ROOT,
            env=dict(PATH=os.environ["PATH"], PLAYWRIGHT_BROWSERS_PATH="0", ANALYTICS_API_TOKEN=token),
        )
        return node.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name", choices=["controls"], nargs="?", default="controls")
    args = parser.parse_args()
    try:
        for signum in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
            signal.signal(signum, lambda number, _: sys.exit(128 + number))
        if supplied := os.environ.get("BROWSER_TEST_URL"):
            sys.exit(journey(supplied))
        for width in ("1280", "375"):
            token = os.urandom(32).hex()
            with application(with_database=True, token=token) as (url, database):
                result = journey(url, width, database, token=token)
            if result:
                sys.exit(result)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, RuntimeError):
        sys.exit("Browser runner failed to prepare or run the journey")
