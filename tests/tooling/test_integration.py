import shutil
import subprocess
import time

from test_review import ReviewFixture, ROOT


class Integration(ReviewFixture):
    def prepare(self):
        for name in ("ci", "integrate"):
            shutil.copy(ROOT / name, self.repo)
        for name in ("verify", "setup"):
            path = self.repo / name
            path.write_text(f"""#!/bin/sh
if test -f "{self.home}/pause-ci"; then
    touch "{self.home}/started"
    while test ! -f "{self.home}/resume"; do sleep .02; done
fi
""")
            path.chmod(0o755)

    def setUp(self):
        super().setUp()
        self.destination = self.home / "feature checkout"
        self.git("worktree", "add", "-b", "feature/example", self.destination, "main")
        self.feature = self.scope
        self.ci = ["--target", "feature/example", "--scope", "ticket"]
        self.scope = ["--base", self.base, *self.ci, "--spec", self.spec, "--ticket", self.ticket]

    def reviewed(self):
        self.simulate(context_overrides={"currentBranch": self.git("branch", "--show-current")})
        self.call("./review", "start", *self.scope)
        self.approve()

    def command(self):
        return ["./integrate", "--destination", self.destination, "--candidate", self.head, *self.scope]

    def test_target_name_as_base_stays_pinned_across_fast_forward(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        self.call(*self.command(), "--base", "feature/example")
        self.assertEqual(self.git("rev-parse", "feature/example"), self.head)

    def test_ticket_needs_both_checks_and_updates_the_destination_checkout(self):
        self.call("./integrate", "--help")
        self.call(*self.command(), ok=False)
        self.reviewed()
        self.call(*self.command(), ok=False)
        self.assertEqual(self.git("rev-parse", "feature/example"), self.base)
        self.call("./ci", "run", *self.ci)
        self.call(*self.command())
        self.assertEqual(self.git("-C", self.destination, "rev-parse", "HEAD"), self.head)
        self.assertEqual(self.git("-C", self.destination, "status", "--porcelain"), "")
        self.call(*self.command(), ok=False)

    def test_only_clean_matching_linked_worktrees_at_exact_revisions_can_integrate(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        self.call(*self.command(), "--candidate", self.head[:12], ok=False)
        for command in ("ci", "review"):
            path = self.repo / command
            original = path.read_bytes()
            path.write_text("#!/bin/sh\ntouch \"$HOME/executed\"\nexit 1\n")
            self.call(*self.command(), ok=False)
            self.assertFalse((self.home / "executed").exists())
            path.write_bytes(original)
        foreign = self.home / "foreign"
        self.git("clone", "-b", "feature/example", self.repo, foreign)
        self.call(*self.command(), "--destination", foreign, ok=False)
        self.git("-C", self.destination, "switch", "--detach")
        self.call(*self.command(), ok=False)
        self.git("-C", self.destination, "switch", "feature/example")
        for root in (self.repo, self.destination):
            marker = root / "untracked"
            marker.touch()
            self.call(*self.command(), ok=False)
            marker.unlink()
        self.assertEqual(self.git("rev-parse", "feature/example"), self.base)

    def test_main_needs_separate_feature_review_ci_and_exact_operator_authorization(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        self.call(*self.command())
        self.repo = self.destination
        self.destination = self.home / "main"
        self.git("worktree", "add", self.destination, "main")
        self.scope = self.feature
        authorized = [*self.command(), "--authorize-main", self.head]
        self.call(*authorized, ok=False)
        self.call("./ci", "run", "--target", "main", "--scope", "feature")
        self.call(*authorized, ok=False)
        self.reviewed()
        self.call(*self.command(), ok=False)
        self.call(*self.command(), "--authorize-main", self.base, ok=False)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.call(*authorized)
        self.repo = self.destination
        self.call("./review", "check", *self.scope)
        self.call("./review", "install")
        remote = self.home / "bare"
        self.git("init", "--bare", remote)
        self.git("push", remote, f"{self.head}:refs/heads/main")
        self.assertEqual(self.git("--git-dir", remote, "rev-parse", "main"), self.head)

    def test_race_loser_must_incorporate_winner_and_repeat_both_checks(self):
        first = self.repo
        second = self.home / "second"
        self.git("worktree", "add", "-b", "other", second, "main")
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        commands = {first: self.command()}
        self.repo = second
        (second / "other").touch()
        self.git("add", "other")
        self.git("commit", "-m", "independent")
        self.head = self.git("rev-parse", "HEAD")
        self.simulate(context_overrides={"currentBranch": "other"}, reviewedFiles=["other"])
        self.call("./review", "start", *self.scope)
        self.approve()
        self.call("./ci", "run", *self.ci)
        commands[second] = self.command()

        processes = {root: subprocess.Popen(cmd, cwd=root, env=self.env, stdout=subprocess.PIPE,
                                            stderr=subprocess.STDOUT) for root, cmd in commands.items()}
        outputs = [process.communicate(timeout=20) for process in processes.values()]
        self.assertEqual(sorted(p.returncode for p in processes.values()), [0, 1], outputs)
        self.repo = next(root for root, p in processes.items() if p.returncode)
        self.call(*commands[self.repo], ok=False)
        self.git("merge", "--no-edit", "feature/example")
        self.head = self.git("rev-parse", "HEAD")
        self.call(*self.command(), ok=False)
        self.call("./ci", "run", *self.ci)
        self.call(*self.command(), ok=False)
        self.simulate(context_overrides={"currentBranch": self.git("branch", "--show-current")},
                      reviewedFiles=["example", "other"])
        self.call("./review", "start", *self.scope)
        self.approve()
        self.call(*self.command())
        self.assertEqual(self.git("rev-parse", "feature/example"), self.head)

    def test_receipt_restarts_wait_for_integration_through_destination_check(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        # Hold Git inside the fast-forward while another process tries to revoke approval.
        hook = self.repo / ".git/hooks/post-merge"
        hook.write_text('#!/bin/sh\ntouch "$HOME/merged"\nwhile [ ! -f "$HOME/resume" ]; do sleep .02; done\n')
        hook.chmod(0o755)
        with subprocess.Popen(self.command(), cwd=self.repo, env=self.env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
            try:
                for _ in range(250):
                    if (self.home / "merged").exists():
                        break
                    time.sleep(.02)
                self.assertTrue((self.home / "merged").exists())
                for cmd in (["./review", "start", *self.scope], ["./ci", "run", *self.ci]):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        subprocess.run(cmd, cwd=self.repo, env=self.env, capture_output=True, timeout=.5)
            finally:
                (self.home / "resume").touch()
            output = process.communicate(timeout=10)
            self.assertEqual(process.returncode, 0, output)

    def test_pending_ci_and_queued_runs_leave_unrelated_integration_available(self):
        self.git("branch", "feature/other", "main")
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        busy = ["--scope", "ticket", "--target", "feature/other"]
        started = self.home / "started"
        resume = self.home / "resume"
        (self.home / "pause-ci").touch()
        runs = []
        try:
            for _ in range(2):
                runs.append(subprocess.Popen(["./ci", "run", *busy], cwd=self.repo, env=self.env,
                                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT))
                for _ in range(250):
                    if started.exists():
                        break
                    time.sleep(.02)
                self.assertTrue(started.exists())
            check = subprocess.run(["./ci", "check", *busy], cwd=self.repo, env=self.env,
                                   capture_output=True, text=True, timeout=2)
            self.assertNotEqual(check.returncode, 0)
            self.assertIn("CI pending", check.stderr)
            result = subprocess.run(self.command(), cwd=self.repo, env=self.env,
                                    capture_output=True, timeout=3)
            self.assertEqual(result.returncode, 0, result.stderr)
        finally:
            resume.touch()
            for process in runs:
                output = process.communicate(timeout=10)
                self.assertEqual(process.returncode, 0, output)
        self.call("./ci", "check", *busy)
