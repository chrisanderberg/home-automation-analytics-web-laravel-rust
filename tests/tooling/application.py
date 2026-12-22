import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def build_artifact(*, stderr=None):
    target = str(ROOT / "target")
    output = subprocess.check_output(
        ["cargo", "build", "--locked", "--message-format=json-render-diagnostics"],
        cwd=ROOT, text=True, stderr=stderr,
        env=dict(os.environ, CARGO_TARGET_DIR=target, CARGO_BUILD_BUILD_DIR=target),
    )
    return next(
        msg for msg in map(json.loads, output.splitlines())
        if msg.get("executable") and "bin" in msg["target"]["kind"]
        and Path(msg["manifest_path"]) == ROOT / "Cargo.toml"
    )
