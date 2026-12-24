import json
import shutil

from git_fixture import GitFixture, ROOT


class ReviewFixture(GitFixture):
    def setUp(self):
        super().setUp()
        self.git("remote", "add", "origin", "https://github.com/synthetic/example.git")
        for name in ("AGENTS.md", "PROJECT.md", "GLOSSARY.md",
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
