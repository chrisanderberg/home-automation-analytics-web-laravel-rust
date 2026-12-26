from contextlib import ExitStack, closing, contextmanager, suppress
import fcntl
import os
import select
import signal
import shutil
import sqlite3
import subprocess
import time

import test_trial
from application import build_artifact
from git_fixture import ROOT
from review_fixture import ReviewFixture


@contextmanager
def race_process(command, **options):
    process = subprocess.Popen(command, start_new_session=True, **options)
    try:
        yield process
    finally:
        if process.returncode is None or not process.stdout.closed:
            # A stalled Git hook may still hold the pipe after Git exits.
            with suppress(ProcessLookupError):
                os.killpg(process.pid, signal.SIGTERM)
            try:
                process.communicate(timeout=2)
            except subprocess.TimeoutExpired:
                with suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGKILL)
                process.stdout.close()
                process.wait(timeout=2)


class Integration(ReviewFixture):
    def test_timeout_stops_stalled_hook_before_it_can_continue(self):
        command = ["sh", "-c", 'echo ready; sleep 1; touch "$HOME/continued"']
        with self.assertRaises(subprocess.TimeoutExpired):
            with race_process(command, cwd=self.repo, env=self.env, stdout=subprocess.PIPE) as process:
                self.assertEqual(process.stdout.readline(), b"ready\n")
                process.communicate(timeout=.1)
        self.assertIsNotNone(process.returncode)
        self.assertFalse((self.home / "continued").exists())

    def prepare(self):
        (self.repo / "storage/app").mkdir(parents=True)
        shutil.copy(ROOT / "storage/app/.gitignore", self.repo / "storage/app")
        for name in ("ci", "integrate", "trial"):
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

    def agent(self, *, migrated=False):
        self.operator = self.repo
        self.git("worktree", "add", "-b", "agent", self.home / "agent", self.head)
        self.repo = self.home / "agent"
        if migrated:
            self.migrate()
        self.call("./integrate", "--register-agent")
        self.reviewed()
        self.call("./ci", "run", *self.ci)

    def test_hidden_index_changes_block_fast_forward(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        for root, flag in ((self.repo, "assume-unchanged"), (self.destination, "skip-worktree")):
            with self.subTest(flag=flag):
                self.git("-C", root, "update-index", "--" + flag, "PROJECT.md")
                (root / "PROJECT.md").write_text("hidden")
                self.assertEqual(self.git("-C", root, "status", "--porcelain"), "")
                self.call(*self.command(), ok=False)
                self.assertEqual(self.git("-C", self.destination, "rev-parse", "HEAD"), self.base)
            self.git("-C", root, "update-index", "--no-" + flag, "PROJECT.md")
            self.git("-C", root, "restore", "PROJECT.md")

    def test_retire_only_registered_source_after_checks_preserving_receipts_and_other_trial(self):
        self.call("./integrate", "--register-agent", ok=False)
        self.agent()
        evidence = self.operator / ".git/haa-ci"
        receipt = next(evidence.glob("*.json"))
        before = receipt.read_bytes()
        build = self.repo / "target"
        build.mkdir()
        (build / "artifact").touch()
        (build / "linked").symlink_to(self.operator, target_is_directory=True)
        (self.operator / ".git/info/exclude").write_text("/target/\n")
        trial = self.trial_fixture()
        with trial.start("evening") as (url, _):
            self.call(*self.command(), "--candidate", self.base, ok=False)
            self.assertTrue(build.exists())
            self.assertIn("Retired", self.call(*self.command()))
            self.assertFalse(self.repo.exists())
            self.assertEqual(receipt.read_bytes(), before)
            self.assertIn("Empty collection", trial.get(url)[0])
            self.repo = self.destination
            self.call("./review", "check", *self.scope)
            self.assertEqual(self.git("-C", self.operator, "rev-parse", "HEAD"), self.head)
            self.assertEqual(self.git("rev-parse", "agent"), self.head)

    def test_retirement_protects_unexpected_ignored_work(self):
        self.agent()
        (self.operator / ".git/info/exclude").write_text("*.log\n")
        notes = self.repo / "notes.log"
        notes.touch()
        self.assertIn("ignored", self.call(*self.command()))
        self.assertTrue(notes.exists())

    def test_retirement_protects_running_dev(self):
        self.agent()
        app = self.repo / "storage/app"
        with (app / "dev.lock").open("w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            self.assertIn("active", self.call(*self.command()))
            self.assertTrue(app.exists())

    def trial_fixture(self):
        trial = test_trial.Trial()
        self.addCleanup(trial.doCleanups)
        trial.setUp()
        return trial

    def stopped_trial(self):
        self.agent()
        trial = self.trial_fixture()
        with trial.start("evening") as (url, _):
            self.assertIn("Empty collection", trial.get(url)[0])
        shutil.copytree(trial.root / "storage/app", self.repo / "storage/app", dirs_exist_ok=True)
        return self.repo / "storage/app/trials/evening"

    def test_retirement_protects_retained_trial(self):
        trial = self.stopped_trial()
        self.assertIn("retained trial", self.call(*self.command()))
        self.assertTrue(trial.exists())

    def test_retirement_accepts_idle_lock_after_trial_retirement(self):
        trial = self.stopped_trial()
        self.call("./trial", "retire", "evening")
        self.assertFalse(trial.exists())
        self.assertTrue((trial.parent.parent / "trial-evening.lock").is_file())
        self.assertIn("Retired", self.call(*self.command()))
        self.assertFalse(self.repo.exists())

    def test_retirement_protects_unique_detached_history(self):
        self.agent()
        self.git("switch", "--detach")
        unique = self.commit("unfinished")
        self.git("switch", "agent")
        self.assertIn("unique", self.call(*self.command()))
        self.assertIn(unique, self.git("reflog", "--format=%H", "HEAD"))

    def test_retirement_requires_retained_ci_evidence(self):
        self.agent()
        hook = self.operator / ".git/hooks/post-merge"
        hook.write_text('#!/bin/sh\nrm "$(git rev-parse --git-common-dir)"/haa-ci/*.json\n')
        hook.chmod(0o755)
        self.assertIn("Skipped retirement", self.call(*self.command()))
        self.assertTrue(self.repo.exists())

    def test_retirement_preserves_nested_operator_checkout_even_inside_build_output(self):
        self.agent()
        (self.operator / ".git/info/exclude").write_text("/target/\n")
        other = self.repo / "target/operator"
        self.git("worktree", "add", other, "main")
        self.assertIn("nested", self.call(*self.command()))
        self.assertEqual(self.git("-C", other, "rev-parse", "HEAD"), self.base)

    def test_retirement_keeps_new_local_configuration(self):
        self.agent()
        (self.operator / ".git/info/exclude").write_text("/.env\n")
        config = self.repo / ".env"
        config.touch()
        self.assertIn("changed since registration", self.call(*self.command()))
        self.assertTrue(config.exists())

    def test_retirement_preserves_ignored_checkout_from_another_repository(self):
        self.agent()
        (self.operator / ".git/info/exclude").write_text("/target/\n")
        foreign = self.home / "foreign"
        self.git("clone", self.operator, foreign)
        nested = self.repo / "target/output/operator"
        self.git("-C", foreign, "worktree", "add", "-b", "operator", nested)
        notes = nested / "example"
        notes.write_text("unfinished")
        self.assertIn("nested", self.call(*self.command()))
        self.assertEqual(notes.read_text(), "unfinished")
        self.assertEqual(self.git("-C", nested, "branch", "--show-current"), "operator")

    def test_retirement_preserves_nested_bare_repository(self):
        self.agent()
        (self.operator / ".git/info/exclude").write_text("/target/\n")
        nested = self.repo / "target/backup"
        self.git("clone", "--bare", self.operator, nested)
        self.assertIn("nested", self.call(*self.command()))
        self.assertEqual(self.git("-C", nested, "rev-parse", "HEAD"), self.head)

    def assert_ref_preserved(self, ref, reason):
        self.agent()
        unique = self.git("commit-tree", "HEAD^{tree}", "-m", "unfinished")
        self.git("update-ref", ref, unique)
        self.assertIn(reason, self.call(*self.command()))
        self.assertEqual(self.git("rev-parse", ref), unique)

    def test_retirement_preserves_private_worktree_ref_outside_head_history(self):
        self.assert_ref_preserved("refs/worktree/save", "private")

    def test_retirement_preserves_unique_original_head(self):
        self.assert_ref_preserved("ORIG_HEAD", "unique")

    def test_retirement_preserves_custom_root_reference(self):
        self.assert_ref_preserved("SAVE_HEAD", "metadata")

    def test_retirement_preserves_fetch_head(self):
        self.agent()
        self.git("fetch", self.operator, "candidate")
        self.assertIn("metadata", self.call(*self.command()))
        self.assertEqual(self.git("rev-parse", "FETCH_HEAD"), self.head)

    def test_retirement_preserves_root_ref_disguised_as_commit_message(self):
        self.assert_ref_preserved("COMMIT_EDITMSG", "unique")

    def test_retirement_preserves_commit_only_on_old_side_of_head_reflog(self):
        self.agent()
        self.git("switch", "--detach")
        unique = self.commit("unfinished")
        self.git("switch", "agent")
        self.git("reflog", "delete", "HEAD@{1}")
        self.assertNotIn(unique, self.git("reflog", "--format=%H", "HEAD"))
        self.assertIn("unique", self.call(*self.command()))
        self.assertTrue(self.repo.exists())

    def test_retirement_skips_malformed_private_reflog(self):
        self.agent()
        log = self.git("rev-parse", "--git-path", "logs/HEAD")
        with open(log, "ab") as entries:
            entries.write(b"truncated entry")
        self.assertIn("malformed HEAD reflog", self.call(*self.command()))
        self.assertTrue(self.repo.exists())

    def migrate(self):
        subprocess.run(
            [build_artifact()["executable"], "migrate"], cwd=self.repo,
            env=dict(APP_ENV="testing", DB_CONNECTION="sqlite", OTEL_SDK_DISABLED="true",
                     DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc"),
            check=True, capture_output=True, timeout=15,
        )

    def test_retirement_accepts_unchanged_database_after_migration_rerun(self):
        self.agent(migrated=True)
        self.migrate()
        (self.repo / "storage/app/database.sqlite").touch()
        self.assertIn("Retired", self.call(*self.command()))
        self.assertFalse(self.repo.exists())

    def test_retirement_preserves_changed_database(self):
        self.agent(migrated=True)
        database = self.repo / "storage/app/database.sqlite"
        with closing(sqlite3.connect(database)) as connection:
            connection.execute("CREATE TABLE unfinished (id INTEGER)")
        self.assertIn("changed since registration", self.call(*self.command()))
        self.assertTrue(database.exists())

    def test_retirement_preserves_replaced_database_with_identical_contents(self):
        self.agent(migrated=True)
        database = self.repo / "storage/app/database.sqlite"
        replacement = self.home / "replacement"
        shutil.copyfile(database, replacement)
        replacement.replace(database)
        self.assertIn("changed since registration", self.call(*self.command()))
        self.assertTrue(database.exists())

    def test_retirement_keeps_worktree_with_held_trial_lock(self):
        self.agent()
        with (self.repo / "storage/app/trial-evening.lock").open("w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            self.assertIn("active", self.call(*self.command()))
            self.assertTrue(self.repo.exists())

    def test_retirement_protects_notes_in_apparent_trial_lock(self):
        self.agent()
        notes = self.repo / "storage/app/trial-evening.lock"
        notes.write_text("unfinished")
        self.assertIn("unexpected process lock", self.call(*self.command()))
        self.assertTrue(notes.exists())

    def test_retirement_checks_database_again_after_development_stops(self):
        self.agent(migrated=True)
        # Finish an in-flight write during the first Git check after registration lookup.
        wrapper = self.home / "git"
        wrapper.write_text(f"""#!/usr/bin/env python3
import fcntl, os, sys
if sys.argv[1:3] == ["worktree", "list"]:
    with open("storage/app/dev.lock", "a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        with open("storage/app/database.sqlite", "ab") as database:
            database.write(b"unfinished")
os.execv({shutil.which("git")!r}, sys.argv)
""")
        wrapper.chmod(0o755)
        self.assertIn("changed since registration", self.call(*self.command()))
        self.assertTrue(self.repo.exists())

    def test_retirement_preserves_checkout_of_ci_waiting_for_integration(self):
        self.agent()
        self.git("branch", "feature/other", "main")
        other = ["--target", "feature/other", "--scope", "ticket"]
        hook = self.operator / ".git/hooks/post-merge"
        hook.write_text('#!/bin/sh\ntouch "$HOME/merged"\nwhile [ ! -f "$HOME/resume" ]; do sleep .02; done\n')
        hook.chmod(0o755)
        options = dict(cwd=self.repo, env=self.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        with race_process(self.command(), **options) as integration:
            try:
                self.wait_for(lambda: (self.home / "merged").exists())
                with race_process(["./ci", "run", *other], **options) as run:
                    try:
                        state = self.operator / ".git/haa-ci"
                        self.wait_for(lambda: len(list(state.glob("*.lock"))) == 2)
                    finally:
                        (self.home / "resume").touch()
                    output = integration.communicate(timeout=15)[0]
                    self.assertEqual(integration.returncode, 0, output)
                    self.assertIn("active", output)
                    result = run.communicate(timeout=15)[0]
                    self.assertEqual(run.returncode, 0, result)
            finally:
                (self.home / "resume").touch()
        self.call("./ci", "check", *other)

    def wait_for(self, condition):
        for _ in range(250):
            if condition():
                return
            time.sleep(.02)
        self.fail("Timed out waiting for integration race")

    def test_target_name_as_base_stays_pinned_across_fast_forward(self):
        self.reviewed()
        self.call("./ci", "run", *self.ci)
        self.assertIn("unregistered", self.call(*self.command(), "--base", "feature/example"))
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

        with ExitStack() as stack:
            processes = {
                root: stack.enter_context(race_process(cmd, cwd=root, env=self.env,
                                                      stdout=subprocess.PIPE, stderr=subprocess.STDOUT))
                for root, cmd in commands.items()
            }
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
        with race_process(self.command(), cwd=self.repo, env=self.env,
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
        with ExitStack() as stack:
            runs = []
            try:
                for _ in range(2):
                    runs.append(stack.enter_context(race_process(
                        ["./ci", "run", *busy], cwd=self.repo, env=self.env,
                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                    )))
                    if len(runs) == 1:
                        self.wait_for(started.exists)
                    else:
                        stream = runs[1].stdout
                        self.assertTrue(select.select([stream], [], [], 5)[0], "Missing CI queue notice")
                        self.assertEqual(stream.readline(), b"Waiting for active CI run\n")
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
