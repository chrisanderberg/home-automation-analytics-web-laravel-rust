import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class GitFixtures(unittest.TestCase):
    def test_synthetic_commits_ignore_external_index_and_signing(self):
        cases = (
            "test_ci.LocalCI.test_ci_uses_only_committed_content_and_disposes_checkout",
            "test_review.ReviewTest.test_start_pins_base_and_rejects_dirty_checkout",
        )
        for case in cases:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as directory:
                index = Path(directory) / "external-index"
                env = dict(os.environ, GIT_INDEX_FILE=str(index), GIT_CONFIG_COUNT="2",
                           GIT_CONFIG_KEY_0="commit.gpgsign", GIT_CONFIG_VALUE_0="true",
                           GIT_CONFIG_KEY_1="gpg.program", GIT_CONFIG_VALUE_1="/bin/false")
                result = subprocess.run(
                    [sys.executable, "-B", "-m", "unittest", case],
                    cwd=Path(__file__).parent, env=env, capture_output=True, timeout=30,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertFalse(index.exists())
