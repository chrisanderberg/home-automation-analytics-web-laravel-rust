from concurrent.futures import ThreadPoolExecutor
import json
import shutil
import subprocess

from git_fixture import GitFixture, ROOT


class Metrics(GitFixture):
    assignment = dict(assignment="example/01", role="implementer", model="astra", effort="low")

    def setUp(self):
        super().setUp()
        shutil.copy(ROOT / "metrics", self.repo)
        self.git("add", ".")
        self.git("commit", "-qm", "Synthetic assignment")

    def record(self, **values):
        self.call("./metrics", "record", stdin=json.dumps(self.assignment | values))

    def summary(self):
        return json.loads(self.call("./metrics", "summary"))

    def test_record_and_summary_use_the_command_checkout(self):
        other = self.home / "other"
        self.git("clone", "-q", self.repo, other)
        env = dict(self.env, GIT_DIR=str(other / ".git"), GIT_WORK_TREE=str(other),
                   GIT_INDEX_FILE=str(other / ".git/index"))
        command = self.repo / "metrics"
        subprocess.run([command, "record"], cwd=other, env=env, text=True,
                       input=json.dumps(self.assignment), check=True, timeout=10)
        self.assertEqual(len(self.summary()), 1)
        self.assertFalse((other / ".git/assignment-metrics.jsonl").exists())
        self.git("-C", other, "rm", self.ticket)
        subprocess.run([command, "record"], cwd=other, env=env, text=True,
                       input=json.dumps(self.assignment), check=True, timeout=10)
        for environment in (self.env, env):
            result = subprocess.check_output([command, "summary"], cwd=other, env=environment,
                                             text=True, timeout=10)
            self.assertEqual(json.loads(result)[0]["segments"], 2)
        self.assertFalse((other / ".git/assignment-metrics.jsonl").exists())

    def test_summary_distinguishes_zero_and_missing(self):
        self.record(elapsed_ms=1200, findings=0, output_tokens=81)
        group, = self.summary()
        for field, value in self.assignment.items():
            self.assertEqual(group[field], value)
        self.assertEqual(group["totals"]["elapsed_ms"], 1200)
        self.assertEqual(group["totals"]["findings"], 0)
        self.assertEqual(group["totals"]["output_tokens"], 81)
        self.assertIsNone(group["totals"]["input_tokens"])
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_invalid_metadata_is_neither_saved_nor_echoed(self):
        for bad in (dict(prompt="private"), dict(model="private"), dict(assignment="private"),
                    dict(role="private"), dict(effort="private"), dict(input_tokens=True),
                    dict(elapsed_ms=-1), dict(findings=1.5), dict(assignment=None)):
            result = subprocess.run(["./metrics", "record"], cwd=self.repo, env=self.env,
                                    text=True, input=json.dumps(self.assignment | bad),
                                    capture_output=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn("private", result.stdout + result.stderr)
        self.assertEqual(self.summary(), [])

    def test_never_display_unvalidated_saved_fields(self):
        path = self.repo / ".git/assignment-metrics.jsonl"
        path.write_text(json.dumps(self.assignment | dict(role="private")) + "\n")
        path.chmod(0o600)
        self.assertEqual(self.partial_summary(), [])

    def partial_summary(self):
        result = subprocess.run(["./metrics", "summary"], cwd=self.repo, env=self.env,
                                text=True, capture_output=True, timeout=10)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("private", result.stdout + result.stderr)
        self.assertIn("Incomplete summary", result.stderr)
        return json.loads(result.stdout)

    def test_interrupted_record_does_not_hide_adjacent_segments(self):
        self.record(findings=1)
        with (self.repo / ".git/assignment-metrics.jsonl").open("ab") as data:
            data.write(b'{"private":"\xff')
        self.record(findings=2)
        group, = self.partial_summary()
        self.assertEqual(group["segments"], 2)
        self.assertEqual(group["totals"]["findings"], 3)

    def test_simultaneous_worktrees_report_partial_coverage_privately(self):
        linked = self.home / "linked"
        self.git("worktree", "add", "--detach", linked)

        def write(i):
            segment = self.assignment | dict(elapsed_ms=50, review_rounds=1 if i else None)
            subprocess.run(["./metrics", "record"], cwd=linked if i % 2 else self.repo,
                           env=self.env, text=True, input=json.dumps(segment), check=True, timeout=10)

        with ThreadPoolExecutor(4) as pool:
            list(pool.map(write, range(8)))
        self.record(effort="medium", verification_ms=100, escalations=1)
        low, medium = self.summary()
        self.assertEqual(low["segments"], 8)
        self.assertEqual(low["totals"]["elapsed_ms"], 400)
        self.assertEqual(low["observed"]["review_rounds"], 7)
        self.assertEqual(medium["totals"]["verification_ms"], 100)
        self.assertEqual(self.git("-C", linked, "status", "--porcelain"), "")
        path = self.repo / ".git/assignment-metrics.jsonl"
        self.assertEqual(path.stat().st_mode & 0o777, 0o600)

    def test_summary_across_tracked_assignments_keeps_model_versions_distinct(self):
        self.record(model="gpt-6.3-astra", quota_wait_ms=10)
        self.record(model="gpt-6.3-astra", assignment="example", quota_wait_ms=50)
        self.record(model="astra", quota_wait_ms=0)
        self.call("./metrics", "record", ok=False,
                  stdin=json.dumps(self.assignment | dict(assignment="example/42")))
        self.record(effort=None)
        self.record(model=None)
        current, unspecified, unknown_effort, unknown_model = json.loads(self.call("./metrics", "summary", "--by-role"))
        self.assertEqual(current["totals"]["quota_wait_ms"], 60)
        self.assertEqual(current["model"], "gpt-6.3-astra")
        self.assertEqual(unspecified["totals"]["quota_wait_ms"], 0)
        self.assertIsNone(unknown_effort["effort"])
        self.assertEqual(unknown_effort["model"], "astra")
        self.assertIsNone(unknown_model["model"])
        self.assertEqual(unknown_model["effort"], "low")
