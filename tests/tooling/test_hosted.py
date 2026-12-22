import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]
SHA = "a" * 40
RUN = dict(headSha=SHA, headBranch="main", event="push", workflowName="CI",
           status="completed", conclusion="success",
           url="https://github.com/example/synthetic/actions/runs/42")


class HostedVerification(unittest.TestCase):
    def report(self, *runs):
        return subprocess.run(
            ["./hosted-report", SHA], cwd=ROOT, input=json.dumps(runs),
            capture_output=True, text=True, timeout=5,
        )

    def test_reports_published_success(self):
        result = self.report(RUN)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(SHA, result.stdout)
        self.assertIn("success", result.stdout)
        self.assertIn(RUN["url"], result.stdout)

    def test_reports_unsuccessful_runs(self):
        for conclusion in ("failure", "cancelled", "timed_out", "skipped"):
            with self.subTest(conclusion=conclusion):
                result = self.report(dict(RUN, conclusion=conclusion))
                self.assertEqual(result.returncode, 1)
                self.assertIn(SHA, result.stdout)
                self.assertIn(conclusion, result.stdout)
                self.assertIn(RUN["url"], result.stdout)

    def test_unconfirmed_results_never_pass(self):
        for runs in ([], [RUN, RUN], [dict(RUN, headSha="b" * 40)],
                     [dict(RUN, headBranch="feature")], [dict(RUN, event="pull_request")],
                     [dict(RUN, workflowName="Other")], [dict(RUN, status="in_progress", conclusion="")]):
            with self.subTest(runs=runs):
                result = self.report(*runs)
                self.assertEqual(result.returncode, 2)
                self.assertIn(SHA, result.stderr)
                self.assertNotIn("success", result.stdout)
