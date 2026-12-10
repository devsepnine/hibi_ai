import hashlib
import json
import sys

from git_fixtures import GitFixture, PausedCheckout


def cleanup_preserves_files_from_unpublished_sources(binary, root):
    for kind in ["hook", "renamed", "unshipped"]:
        CleanupCase(binary, root, kind).run()
        print(f"PASS protected cleanup: {kind}", flush=True)


class CleanupCase:
    def __init__(self, binary, root, kind):
        self.kind = kind
        self.fixture = GitFixture(binary, root, f"cleanup-{kind}")
        self.fixture.env.pop("CLAUDE_CONFIG_DIR", None)
        self.dest = self.fixture.home / ".claude"
        self.settings = self.dest / "settings.json"
        self.manifest = self.fixture.home / ".hibi/install.json"
        self.original_settings = {"env": {"KEEP": "user"}}

    def run(self):
        self.prepare()
        self.open_workspace()
        self.assert_preserved()
        paused = PausedCheckout(self.fixture)
        try:
            paused.start()
            self.open_workspace(blocked=True)
            self.assert_preserved()
        finally:
            paused.reject()
        self.open_workspace()
        self.assert_preserved()
        paused.publish()
        self.open_workspace()
        assert not self.installed.exists(), "Published cleanup never removed the retired file"
        assert json.loads(self.settings.read_text()) == {"env": {"KEEP": "user"}}
        if self.kind == "unshipped":
            record = json.loads(self.manifest.read_text())
            assert self.component_id not in record["components"]
            assert self.component_id not in record.get("hashes", {})

    def prepare(self):
        fixture = self.fixture
        (fixture.remote / "agents/stable.md").write_text("stable\n")
        if self.kind == "hook":
            self.prepare_hook()
        elif self.kind == "renamed":
            self.prepare_renamed()
        else:
            self.prepare_unshipped()
        fixture.commit("pending cleanup source")
        self.installed = self.dest / self.component_id
        self.installed.parent.mkdir(parents=True, exist_ok=True)
        self.installed.write_text("installed file must survive rejected source\n")
        self.installed.chmod(0o755)
        self.settings.write_text(json.dumps(self.original_settings))
        self.manifest.write_text(json.dumps({
            "source": "https://example.invalid/bundle.git", "version": "v2.5.2", "target": ".claude",
            "updated_at": "2026-12-10T00:00:00Z", "components": [self.component_id],
            "hashes": {self.component_id: hashlib.sha256(self.installed.read_bytes()).hexdigest()},
        }))
        self.before = {path: path.read_bytes() for path in [self.installed, self.settings, self.manifest]}

    def prepare_hook(self):
        fixture = self.fixture
        suffix = "macos" if sys.platform == "darwin" else "linux"
        self.component_id = f"hooks/retired-probe_{suffix}"
        path = "hooks/retired-probe/hook.yaml"
        definition = fixture.remote / path
        definition.parent.mkdir(parents=True)
        definition.write_text("name: retired-probe\nevent: PreToolUse\ntype: command\ndeprecated: true\n")
        link = fixture.bundle / path
        link.parent.mkdir(parents=True)
        link.symlink_to(fixture.cache / path)
        self.original_settings["hooks"] = {"PreToolUse": [{"hooks": [{
            "type": "command", "command": f"~/.claude/{self.component_id}",
        }]}]}

    def prepare_renamed(self):
        fixture = self.fixture
        self.component_id = "skills/iced_rs/SKILL.md"
        successor = fixture.remote / "skills/iced-rs"
        successor.mkdir(parents=True)
        (successor / "SKILL.md").write_text("published successor\n")
        old = fixture.bundle / self.component_id
        old.parent.mkdir(parents=True)
        old.write_text("still shipped old name\n")
        (fixture.bundle / "skills/iced-rs").symlink_to(fixture.cache / "skills/iced-rs")

    def prepare_unshipped(self):
        fixture = self.fixture
        self.component_id = "skills/obsolete/SKILL.md"
        kept = fixture.remote / "skills/kept/SKILL.md"
        kept.parent.mkdir(parents=True)
        kept.write_text("stable\n")
        (fixture.bundle / "skills").symlink_to(fixture.cache / "skills")

    def assert_preserved(self):
        for path, expected in self.before.items():
            assert path.is_file() and path.read_bytes() == expected, f"Rejected source changed {path}"

    def open_workspace(self, blocked=False):
        return self.fixture.workspace(blocked)
