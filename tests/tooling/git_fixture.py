"""Keep synthetic repositories independent of the invoking Git process."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]


def git_environment():
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    return dict(env, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")


class GitFixture(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = Path(temp.name)
        self.repo = self.home / "repo"
        self.repo.mkdir()
        self.env = {**git_environment(), "HOME": str(self.home),
                    "PATH": f"{self.home}:{os.environ['PATH']}"}
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Synthetic")
        self.git("config", "user.email", "test@example.invalid")
        self.spec = ".scratch/example/spec.md"
        self.ticket = ".scratch/example/issues/01-example.md"
        for name in (self.spec, self.ticket):
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("Synthetic")

    def call(self, *args, ok=True, stdin=None):
        result = subprocess.run(args, cwd=self.repo, env=self.env, text=True, input=stdin,
                                capture_output=True, timeout=30)
        self.assertEqual(result.returncode == 0, ok, result.stderr + result.stdout)
        return result.stdout.strip()

    def git(self, *args):
        return self.call("git", *args)
