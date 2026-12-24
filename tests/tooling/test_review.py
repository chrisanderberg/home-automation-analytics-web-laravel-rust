import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import unittest

from git_fixture import git_environment


ROOT = Path(__file__).resolve().parents[2]


class ReviewFixture(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = Path(temp.name)
        self.repo = self.home / "repo"
        self.repo.mkdir()
        self.env = {**git_environment(), "HOME": str(self.home),
                    "PATH": f"{self.home}:{os.environ['PATH']}"}
        self.git("init", "-q", "-b", "main")
        self.git("remote", "add", "origin", "https://github.com/synthetic/example.git")
        self.git("config", "user.name", "Synthetic")
        self.git("config", "user.email", "test@example.invalid")
        self.spec = ".scratch/example/spec.md"
        self.ticket = ".scratch/example/issues/01-example.md"
        for name in ("AGENTS.md", "PROJECT.md", "GLOSSARY.md", self.spec, self.ticket,
                     ".agents/skills/project-review/SKILL.md", ".coderabbit.yaml",
                     "docs/adr/0001-example.md"):
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("Synthetic")
        upstream = self.home / ".codex/skills/code-review/SKILL.md"
        upstream.parent.mkdir(parents=True)
        upstream.write_text("Upstream")
        if (ROOT / "review").exists():
            shutil.copy(ROOT / "review", self.repo)
        self.prepare()
        self.base = self.commit("initial")
        self.git("switch", "-c", "candidate")
        self.head = self.commit("change")
        self.scope = ["--base", self.base, "--target", "main", "--scope", "feature",
                      "--spec", self.spec]

    def prepare(self):
        pass

    def call(self, *args, ok=True, stdin=None):
        result = subprocess.run(args, cwd=self.repo, env=self.env, text=True, input=stdin,
                                capture_output=True, timeout=30)
        self.assertEqual(result.returncode == 0, ok, result.stderr + result.stdout)
        return result.stdout.strip()

    def git(self, *args):
        return self.call("git", *args)

    def commit(self, value):
        (self.repo / "example").write_text(value)
        self.git("add", ".")
        self.git("commit", "-qm", value)
        return self.git("rev-parse", "HEAD")

    def usage(self, remaining=2, repository="synthetic/example", *,
              included=None, **overrides):
        event = dict(type="status", phase="usage", status="complete",
                     includedReviews=dict(state="available", remaining=remaining, limit=3,
                                          repository=repository, rollingWindowMs=60000,
                                          fullCapacityInMs=40000),
                     organization="private-synthetic")
        event["includedReviews"].update(included or {})
        event.update(overrides)
        (self.home / "usage").write_text(json.dumps(event))

    def simulate(self, *, context_overrides=None, progress=(), **overrides):
        context = dict(type="review_context", reviewType="committed", currentBranch="candidate",
                       baseBranch="main", baseCommit=self.base, workingDirectory=str(self.repo),
                       expectedDuration="Synthetic")
        context.update(context_overrides or {})
        complete = dict(type="complete", status="review_completed", outcome="completed",
                        reviewedFiles=["example"], findings=0, message="Review completed",
                        gate=dict(threshold="info", status="passed", blockingFindings=0))
        complete.update(overrides)
        output = "\n".join(json.dumps(x) for x in [
            context, *progress, dict(type="heartbeat", status="reviewing"), complete])
        self.fake_cli(f"cat <<'EOF'\n{output}\nEOF\n")

    def fake_cli(self, script):
        cli = self.home / "coderabbit"
        self.usage()
        cli.write_text('''#!/bin/sh
if [ "$*" = "usage --agent" ]; then
    if [ "$SYNTHETIC_WARNING" = yes ]; then echo private-synthetic >&2; fi
    cat "$HOME/usage"
    exit "${SYNTHETIC_USAGE_STATUS:-0}"
fi
printf "%s\\n" "$@" > "$HOME/args"
''' + script)
        cli.chmod(0o700)

    def approve(self, ok=True):
        self.call("./review", "run", "--standards-pass", self.head,
                  "--spec-pass", self.head, "--synthetic", ok=ok)


class ReviewTest(ReviewFixture):
    def test_capacity_must_match_github_origin_before_submission(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.usage(repository="synthetic/other")
        self.approve(ok=False)
        self.assertFalse((self.home / "args").exists())
        self.call("./review", "check", *self.scope, ok=False)
        self.git("remote", "set-url", "origin", "git@github.com:synthetic/other.git")
        self.approve()
        self.call("./review", "check", *self.scope)

    def test_schedule_recommends_a_recheck_without_disclosing_usage(self):
        self.simulate()
        self.usage(0, included=dict(nextAvailableInMs=3001))
        result = subprocess.run(["./review", "schedule", "--queue", "ready:candidate"],
                                cwd=self.repo, env=self.env, text=True, capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Recheck in 4 seconds", result.stderr)
        self.assertNotIn("private-synthetic", result.stdout + result.stderr)
        self.assertNotIn("synthetic/example", result.stdout + result.stderr)

    def test_run_rechecks_queue_when_capacity_changes(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        queue = ["--reserve-final", "--queue", "blocker:other", "final:candidate"]
        submit = ["./review", "run", "--standards-pass", self.head,
                  "--spec-pass", self.head, "--synthetic", *queue]
        self.call(*submit, ok=False)
        self.assertFalse((self.home / "args").exists())
        self.usage(1)
        self.call(*submit)
        self.call("./review", "check", *self.scope)

    def test_schedule_prioritizes_blockers_and_protects_last_slot(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        queue = ["./review", "schedule", "--reserve-final", "--queue", "ready:unrelated"]
        self.assertIn("Next unrelated", self.call(*queue))
        self.assertIn("Next first", self.call(*queue, "blocker:first", "blocker:second"))
        self.usage(1)
        self.assertIn("remaining 1", self.call(*queue, ok=False))
        self.assertIn("Next candidate", self.call(*queue, "final:candidate", "blocker:first"))
        self.assertIn("Next prerequisite", self.call(*queue, "blocker:first", "required:prerequisite"))
        self.call("./review", "check", *self.scope, ok=False)
        self.assertFalse((self.home / "args").exists())

    def test_complete_partially_used_capacity_allows_submission(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        for timing in [{}, dict(nextAvailableInMs=0)]:
            with self.subTest(included=timing):
                self.usage(2, included=timing)
                self.approve()
                self.call("./review", "check", *self.scope)

    def test_uncertain_usage_revokes_approval_without_submission(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        event_changes = [dict(status="unknown"), dict(status="partial"), dict(warning="partial")]
        capacity_changes = [
            dict(remaining=True), dict(remaining=4), dict(remaining=1.2),
            dict(state="unknown"), dict(nextAvailableInMs=1),
            dict(nextAvailableInMs=-1), dict(nextAvailableInMs=False),
            dict(rollingWindowMs=0), dict(rollingWindowMs=True),
            dict(fullCapacityInMs=-1), dict(fullCapacityInMs=False),
        ]
        for change in event_changes + [dict(included=c) for c in capacity_changes]:
            (self.home / "args").unlink(missing_ok=True)
            with self.subTest(change=change):
                self.usage(**change)
                self.approve(ok=False)
                self.assertFalse((self.home / "args").exists())
        self.usage()
        for env in ["SYNTHETIC_WARNING", "SYNTHETIC_USAGE_STATUS"]:
            self.env[env] = "yes" if env == "SYNTHETIC_WARNING" else "1"
            self.approve(ok=False)
            del self.env[env]
        usage = self.home / "usage"
        original = usage.read_text()
        for invalid in ["", original + "\n" + original, original.replace(
                '"remaining": 2', '"remaining": 0, "remaining": 2')]:
            usage.write_text(invalid)
            self.approve(ok=False)
        self.assertFalse((self.home / "args").exists())
        self.call("./review", "check", *self.scope, ok=False)

    def test_review_waits_for_included_capacity_and_rechecks_on_resume(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.usage(0)
        self.approve(ok=False)
        self.assertFalse((self.home / "args").exists())
        self.call("./review", "check", *self.scope, ok=False)
        self.usage(1)
        self.approve()
        self.call("./review", "check", *self.scope)

    def test_start_rejects_hidden_index_changes(self):
        for flag in ("assume-unchanged", "skip-worktree"):
            with self.subTest(flag=flag):
                self.git("update-index", "--" + flag, "example")
                (self.repo / "example").write_text("hidden")
                self.assertEqual(self.git("status", "--porcelain"), "")
                self.call("./review", "start", *self.scope, ok=False)
            self.git("update-index", "--no-" + flag, "example")
            self.git("restore", "example")

    def test_start_pins_base_and_rejects_dirty_checkout(self):
        self.assertIn(self.base, self.call("./review", "start", *self.scope))
        self.commit("correction")
        self.call("./review", "start", *self.scope, "--base", self.head, ok=False)
        self.call("./review", "start", *self.scope)
        (self.repo / "untracked").touch()
        self.call("./review", "start", *self.scope, ok=False)

    def test_main_cannot_be_a_ticket_source(self):
        self.git("branch", "feature/example", self.base)
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        self.call("./review", "start", *self.scope, "--target", "feature/example",
                  "--scope", "ticket", "--ticket", self.ticket, ok=False)

    def test_branch_reuse_requires_integration_of_latest_verified_candidate(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        next_scope = [*self.scope, "--scope", "standalone", "--ticket", self.ticket]
        self.commit("next change")
        self.call("./review", "start", *next_scope, ok=False)
        self.git("branch", "-f", "main", self.head)
        next_scope.extend(["--base", self.head])
        receipt = next((self.repo / ".git/haa-reviews").glob("*.json"))
        original = receipt.read_bytes()
        receipt.write_text("{}")
        self.call("./review", "start", *next_scope, ok=False)
        receipt.write_bytes(original)
        self.call("./review", "start", *next_scope)
        self.call("./review", "start", *self.scope, ok=False)
        self.git("switch", "main")
        self.call("./review", "check", *self.scope)
        push = f"{self.head} {self.head} refs/heads/main {self.base}\n"
        self.call("./review", "pre-push", stdin=push)

    def test_review_requires_current_passes_and_preserves_evidence_after_fast_forward(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.call("./review", "check", *self.scope, ok=False)
        self.call("./review", "run", "--standards-pass", self.head, "--synthetic", ok=False)
        self.call("./review", "run", "--standards-pass", self.base,
                  "--spec-pass", self.head, "--synthetic", ok=False)
        self.assertFalse((self.home / "args").exists())
        self.approve()
        args = (self.home / "args").read_text().splitlines()
        for option in ["--fresh", "--committed", "--agent", "--gate", "info",
                       "--base-commit", self.base, ".coderabbit.yaml", self.spec, self.ticket]:
            self.assertIn(option, args)
        self.assertNotIn("--use-credits", args)
        self.call("./review", "check", *self.scope)
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        self.call("./review", "check", *self.scope)
        self.call("./review", "check", *self.scope, "--scope", "standalone",
                  "--ticket", self.ticket, ok=False)

    def test_known_progress_requires_an_explicit_clean_completion(self):
        self.call("./review", "start", *self.scope)
        start = dict(type="status", phase="setup", status="setting_up", message="Preparing review")
        writing = dict(type="status", phase="analyzing", status="reviewing", message="Writing review comments")
        for event in (dict(start, status="review_skipped", message="Skipping review"),
                      dict(start, status="failed"), dict(writing, message="Warning"),
                      dict(writing, warning="partial"), dict(writing, phase="unknown"),
                      dict(writing, status="usage_cap_approaching"), dict(writing, type="error"),
                      dict(writing, status="unknown")):
            with self.subTest(event=event):
                self.simulate(progress=[start, writing])
                self.approve()
                self.call("./review", "check", *self.scope)
                self.simulate(progress=[start, event, writing])
                self.approve(ok=False)
                self.call("./review", "check", *self.scope, ok=False)
        self.simulate(progress=[start, writing], status="review_skipped")
        self.approve(ok=False)

    def test_late_success_cannot_replace_a_newer_failure(self):
        self.call("./review", "start", *self.scope)
        self.simulate()
        cli = self.home / "coderabbit"
        with cli.open("a") as script:
            script.write(f"""
if [ "$SECOND_RUN" = yes ]; then
    touch "$HOME/overlap"
    exit 1
fi
./review start {shlex.join(self.scope)} >/dev/null || exit 1
SECOND_RUN=yes ./review run --standards-pass {self.head} --spec-pass {self.head} --synthetic >/dev/null 2>&1 || touch "$HOME/failed"
exit 0
""")
        self.approve(ok=False)
        self.assertTrue((self.home / "failed").exists())
        self.assertFalse((self.home / "overlap").exists())
        self.call("./review", "check", *self.scope, ok=False)

    def test_ambiguous_or_failed_reviews_revoke_approval(self):
        self.call("./review", "start", *self.scope)

        def establish_approval():
            self.simulate()
            self.approve()
            self.call("./review", "check", *self.scope)

        for context in [dict(baseBranch={}), dict(expectedDuration={"warning": "partial"}),
                        dict(baseBranch=""), dict(expectedDuration="   ")]:
            with self.subTest(context=context):
                establish_approval()
                self.simulate(context_overrides=context)
                self.approve(ok=False)
                self.call("./review", "check", *self.scope, ok=False)
        for change in [dict(findings=1), dict(findings=False), dict(warning="partial"),
                       dict(status="incomplete"), dict(outcome="quota"), dict(reviewedFiles=[]),
                       dict(message="Warning"), dict(gate={"status": "failed"})]:
            establish_approval()
            self.simulate(**change)
            self.approve(ok=False)
            self.call("./review", "check", *self.scope, ok=False)
        for script in ["exit 1", "echo warning >&2"]:
            establish_approval()
            with (self.home / "coderabbit").open("a") as cli:
                cli.write(script + "\n")
            self.approve(ok=False)
            self.call("./review", "check", *self.scope, ok=False)
        for script in ["echo malformed", "echo '{}'", "true"]:
            establish_approval()
            self.fake_cli(script)
            self.approve(ok=False)
            self.call("./review", "check", *self.scope, ok=False)

    def test_guard_preserves_existing_hooks_and_checks_the_pushed_revision(self):
        hook = self.repo / ".git/hooks/pre-push"
        hook.parent.mkdir(exist_ok=True)
        hook.write_text("existing")
        self.call("./review", "install", ok=False)
        self.assertEqual(hook.read_text(), "existing")
        hook.unlink()
        self.call("./review", "install")
        self.call("./review", "install")
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        push = f"{self.head} {self.head} refs/heads/main {self.base}\n"
        self.call(str(hook), stdin=push, ok=False)
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        self.call(str(hook), stdin=push)
        for source in ("refs/heads/main", "HEAD", self.head[:10], self.base):
            with self.subTest(source=source):
                self.call(str(hook), stdin=push.replace(self.head, source, 1), ok=False)
        self.call(str(hook), stdin=push.replace(self.base, "0" * len(self.base)))
        self.call(str(hook), stdin=push + push.replace(self.head, self.base), ok=False)
        self.call(str(hook), stdin=push.replace(self.base, self.head), ok=False)
        self.call(str(hook), stdin=push.replace("main", "other"), ok=False)
        (self.repo / "example").write_text("dirty")
        self.call(str(hook), stdin=push, ok=False)
        self.git("restore", "example")
        log = next((self.repo / ".git/haa-reviews").glob("*.log"))
        log.write_bytes(log.read_bytes() + b" ")
        self.call(str(hook), stdin=push, ok=False)

    def test_guard_skips_stale_receipts_but_requires_a_matching_success(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        self.git("switch", "-c", "standalone")
        self.simulate(context_overrides={"currentBranch": "standalone"})
        self.call("./review", "start", *self.scope, "--scope", "standalone", "--ticket", self.ticket)
        self.approve()
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        push = f"{self.head} {self.head} refs/heads/main {self.base}\n"
        first, second = (self.repo / ".git/haa-reviews").glob("*.json")
        for path in (first, second):
            original = path.read_bytes()
            path.write_text("{}")
            self.call("./review", "pre-push", stdin=push)
            path.write_bytes(original)
        first.with_suffix(".log").unlink()
        self.call("./review", "pre-push", stdin=push)
        wrong = push.replace(self.base, self.head)
        self.call("./review", "pre-push", stdin=wrong, ok=False)
        second.with_suffix(".log").unlink()
        self.call("./review", "pre-push", stdin=push, ok=False)

    def test_only_pinned_publication_while_main_matches_review(self):
        remote = str(self.home / "synthetic.git")
        self.git("init", "--bare", "-q", "-b", "main", remote)
        self.call("./review", "install")
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        publish = ["git", "push", "--dry-run", remote]
        pinned = f"{self.head}:refs/heads/main"
        self.call(*publish, pinned)
        self.call(*publish, "main:refs/heads/main", ok=False)
        self.commit("advanced after approval")
        self.call(*publish, pinned, ok=False)

    def test_changed_target_and_altered_receipt_invalidate_review(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        receipt = next((self.repo / ".git/haa-reviews").glob("*.json"))
        original = receipt.read_bytes()
        receipt.write_text(json.dumps({**json.loads(original), "findings": False}))
        self.call("./review", "check", *self.scope, ok=False)
        receipt.write_text(json.dumps({**json.loads(original), "findings": 1}))
        self.call("./review", "check", *self.scope, ok=False)
        receipt.write_bytes(original)
        self.git("switch", "main")
        self.commit("parallel")
        self.git("switch", "candidate")
        self.call("./review", "check", *self.scope, ok=False)

    def test_restart_reopens_gate_and_rejects_wrong_context_or_database(self):
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        self.call("./review", "start", *self.scope)
        self.call("./review", "check", *self.scope, ok=False)
        cli = self.home / "coderabbit"
        cli.write_text(cli.read_text().replace('"candidate"', '"other"'))
        self.approve(ok=False)
        (self.repo / "sample.sqlite").touch()
        self.commit("private")
        self.call("./review", "start", *self.scope, ok=False)

    def test_ticket_cannot_certify_feature_even_in_another_worktree(self):
        self.git("branch", "feature/example", self.base)
        self.simulate()
        ticket = ["--base", self.base, "--target", "feature/example", "--scope", "ticket",
                  "--spec", self.spec, "--ticket", self.ticket]
        self.call("./review", "start", *ticket)
        self.approve()
        self.call("./review", "check", *ticket)
        self.git("worktree", "add", str(self.home / "destination"), "feature/example")
        self.repo = self.home / "destination"
        self.git("merge", "--ff-only", "candidate")
        self.call("./review", "check", *ticket)
        self.call("./review", "check", *self.scope, ok=False)
        (self.home / ".codex/skills/code-review/SKILL.md").write_text("Updated")
        self.call("./review", "check", *ticket, ok=False)

    def test_sensitive_environment_paths_block_review(self):
        (self.repo / ".env.example").touch()
        self.commit("template")
        self.call("./review", "start", *self.scope)
        for name in ("production.env", "nested/Compose.ENV", "server.env.local", ".env.production"):
            with self.subTest(name=name):
                path = self.repo / name
                path.parent.mkdir(exist_ok=True)
                path.touch()
                self.commit(name)
                self.call("./review", "start", *self.scope, ok=False)
                path.unlink()

    def test_rename_requires_both_paths_and_complete_asset_and_lockfile_coverage(self):
        self.git("restore", "--source", self.base, "--", "example")
        self.git("mv", "example", "renamed")
        (self.repo / "package-lock.json").write_text("{}")
        (self.repo / "asset.svg").write_text("<svg/>")
        self.git("add", ".")
        self.git("commit", "-qm", "rename and add assets")
        self.head = self.git("rev-parse", "HEAD")
        self.call("./review", "start", *self.scope)
        files = ["example", "renamed", "package-lock.json", "asset.svg"]
        for omitted in files:
            with self.subTest(omitted=omitted):
                self.simulate(reviewedFiles=files)
                self.approve()
                self.call("./review", "check", *self.scope)
                self.simulate(reviewedFiles=[name for name in files if name != omitted])
                self.approve(ok=False)
                self.call("./review", "check", *self.scope, ok=False)

    def test_review_covers_exact_diff_from_original_base(self):
        (self.repo / "second").touch()
        self.head = self.commit("correction")
        self.call("./review", "start", *self.scope)
        for files in [["unrelated"], ["example"], ["example", "example"]]:
            with self.subTest(files=files):
                self.simulate(reviewedFiles=files)
                self.approve(ok=False)
                self.call("./review", "check", *self.scope, ok=False)
        self.simulate(reviewedFiles=["second", "example"])
        self.approve()

    def test_changed_target_tip_after_fast_forward_blocks_check_and_push(self):
        self.git("branch", "-f", "main", self.head)
        self.head = self.commit("correction")
        self.simulate()
        self.call("./review", "start", *self.scope)
        self.approve()
        self.git("switch", "main")
        self.git("merge", "--ff-only", "candidate")
        self.call("./review", "check", *self.scope)
        receipt = next((self.repo / ".git/haa-reviews").glob("*.json"))
        altered = json.loads(receipt.read_text())
        altered["candidate"]["target_tip"] = self.base
        receipt.write_text(json.dumps(altered))
        self.call("./review", "check", *self.scope, ok=False)
        push = f"{self.head} {self.head} refs/heads/main {self.base}\n"
        self.call("./review", "pre-push", stdin=push, ok=False)
