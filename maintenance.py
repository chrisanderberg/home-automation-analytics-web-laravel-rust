"""Back up or restore a stopped Compose installation."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile


def local_docker_environment(env):
    endpoint = subprocess.run(
        ["docker", "context", "inspect", "--format", "{{.Endpoints.docker.Host}}"],
        env=env, capture_output=True, text=True, timeout=10,
    )
    if endpoint.returncode or not endpoint.stdout.strip().startswith("unix:///"):
        raise RuntimeError("Docker requires a local Unix socket")
    env.pop("DOCKER_CONTEXT", None)
    env["DOCKER_HOST"] = endpoint.stdout.strip()
    return env


def run(project, action, **streams):
    if not re.fullmatch(r"[a-z0-9][a-z0-9_-]*", project):
        raise SystemExit("Expected a Compose project name")
    env = local_docker_environment(os.environ.copy())
    volume = project + "_data"
    owner = subprocess.check_output([
        "docker", "volume", "inspect", "--format",
        '{{index .Labels "com.docker.compose.project"}}', volume,
    ], env=env, text=True).strip()
    if owner != project:
        raise SystemExit("Volume does not belong to the requested project")
    script = Path(__file__).with_name("recovery.py").read_text()
    migrations = sorted(path.stem for path in Path(__file__).with_name("database").glob("migrations/*.rs"))
    subprocess.run([
        "docker", "run", "--rm", "-i", "--log-driver", "none", "--network", "none", "--user", "10001:10001",
        "-v", volume + ":/data", "python:3.13-slim-bookworm", "python", "-c", script, action, *migrations,
    ], check=True, env=env, **streams)


def execute(restoring):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("project")
    parser.add_argument("archive", type=Path)
    if restoring:
        parser.add_argument("--replace", action="store_true", help="confirm replacement of existing data")
    args = parser.parse_args()
    if restoring:
        with args.archive.open("rb") as source:
            run(args.project, "replace" if args.replace else "restore", stdin=source)
        return
    with tempfile.TemporaryDirectory(dir=args.archive.parent) as directory:
        temporary = Path(directory) / "backup.zip"
        with temporary.open("xb") as output:
            os.fchmod(output.fileno(), 0o600)
            run(args.project, "backup", stdin=subprocess.DEVNULL, stdout=output)
            os.fsync(output.fileno())
        with zipfile.ZipFile(temporary) as archive:
            if archive.namelist() != ["database.sqlite"] or archive.testzip():
                raise SystemExit("Backup verification failed")
        os.link(temporary, args.archive)
        parent = os.open(args.archive.parent, os.O_RDONLY | os.O_DIRECTORY)
        try:
            os.fsync(parent)
        finally:
            os.close(parent)


def main(*, restoring):
    try:
        execute(restoring)
    except subprocess.SubprocessError:
        raise SystemExit("Maintenance failed")
    except (OSError, RuntimeError, zipfile.BadZipFile) as error:
        raise SystemExit(str(error))
