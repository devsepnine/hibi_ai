import hashlib
import json
import shutil
import sys

from git_cleanup_smoke import CleanupCase
from git_fixtures import PausedCheckout
from smoke_support import ScreenText, terminal


CONTENT = "installed file must survive rejected source\n"


def cleanup_locks_destinations_and_metadata(binary, root):
    for outcome in ["success", "reject"]:
        for kind in ["hook", "renamed", "unshipped"]:
            case = DestinationCase(binary, root / f"destination-{kind}-{outcome}", kind)
            case.run_destination(outcome)
            print(f"PASS destination cleanup: {kind} {outcome}", flush=True)
        for kind in ["leaf", "settings", "receipt", "manifest"]:
            case = MetadataCase(binary, root / f"metadata-{kind}-{outcome}", kind)
            case.run_metadata(outcome)
            print(f"PASS metadata cleanup: {kind} {outcome}", flush=True)


def assert_checkout_unchanged(fixture):
    assert not fixture.git("-C", str(fixture.cache), "diff", "--name-only").stdout
    assert not fixture.git("-C", str(fixture.cache), "diff", "--cached", "--name-only").stdout


class DestinationCase(CleanupCase):
    def prepare(self):
        super().prepare()
        category = "hooks" if self.kind == "hook" else "skills"
        shutil.rmtree(self.dest / category)
        target = "hook-storage" if self.kind == "hook" else "skills"
        (self.dest / category).symlink_to(self.fixture.cache / target)

    def prepare_hook(self):
        suffix = "macos" if sys.platform == "darwin" else "linux"
        self.component_id = f"hooks/retired-probe_{suffix}"
        definition = self.fixture.bundle / "hooks/retired-probe/hook.yaml"
        definition.parent.mkdir(parents=True)
        definition.write_text("name: retired-probe\nevent: PreToolUse\ntype: command\ndeprecated: true\n")
        executable = self.fixture.remote / f"hook-storage/retired-probe_{suffix}"
        executable.parent.mkdir(parents=True)
        executable.write_text(CONTENT)
        self.original_settings["hooks"] = {"PreToolUse": [{"hooks": [{
            "type": "command", "command": f"~/.claude/{self.component_id}",
        }]}]}

    def prepare_renamed(self):
        self.component_id = "skills/iced_rs/SKILL.md"
        for name in ["iced_rs", "iced-rs"]:
            path = self.fixture.bundle / f"skills/{name}/SKILL.md"
            path.parent.mkdir(parents=True)
            path.write_text("shipped\n")
        self.remote_skill()

    def prepare_unshipped(self):
        self.component_id = "skills/obsolete/SKILL.md"
        path = self.fixture.bundle / "skills/kept/SKILL.md"
        path.parent.mkdir(parents=True)
        path.write_text("kept\n")
        self.remote_skill()

    def remote_skill(self):
        path = self.fixture.remote / self.component_id
        path.parent.mkdir(parents=True)
        path.write_text(CONTENT)

    def run_destination(self, outcome):
        self.prepare()
        self.open_workspace()
        assert self.settings.read_bytes() == self.before[self.settings]
        self.manifest.write_bytes(self.before[self.manifest])
        paused = PausedCheckout(self.fixture)
        self.fixture.env["HIBI_CHECKOUT_EXIT"] = "0" if outcome == "success" else "1"
        try:
            paused.start()
            self.open_workspace(blocked=True)
            self.assert_preserved()
            assert_checkout_unchanged(self.fixture)
        finally:
            paused.finish(success=outcome == "success")
        for path in [self.settings, self.manifest]:
            assert path.read_bytes() == self.before[path]
        if outcome == "reject":
            assert not self.fixture.cache.exists()
            paused.publish()
        assert_checkout_unchanged(self.fixture)
        self.fixture.sources.write_text("auto_update: false\nsources: []\n")
        self.open_workspace()
        assert not self.installed.exists()
        assert json.loads(self.settings.read_text()) == {"env": {"KEEP": "user"}}
        if self.kind == "unshipped":
            record = json.loads(self.manifest.read_text())
            assert self.component_id not in record["components"]
            assert self.component_id not in record.get("hashes", {})


class MetadataCase(DestinationCase):
    def __init__(self, binary, root, metadata):
        super().__init__(binary, root, "unshipped" if metadata == "manifest" else "hook")
        self.metadata = metadata

    def prepare(self):
        CleanupCase.prepare(self)
        self.command = f"~/.claude/{self.component_id}"
        self.user_group = {"hooks": [{"type": "command", "command": self.command, "timeout": 99}]}
        if self.kind == "hook":
            self.original_settings["hooks"]["Stop"] = [self.user_group]
            self.settings.write_text(json.dumps(self.original_settings))
        data = self.fixture.remote / "data"
        data.mkdir()
        self.local_original = {path: path.read_bytes() for path in [self.installed, self.settings, self.manifest]}
        self.receipt = self.dest / "hooks/.hibi-registrations" / (hashlib.sha256(self.command.encode()).hexdigest() + ".json")
        targets = {"leaf": (self.installed, "binary", CONTENT),
                   "settings": (self.settings, "settings.json", self.settings.read_text()),
                   "receipt": (self.receipt, "receipt.json", json.dumps({
                       "retired-probe": {"event": "PreToolUse", "entry": self.original_settings.get("hooks", {}).get("PreToolUse", [{}])[0]},
                       "unrelated-owner": {"event": "Stop", "entry": self.user_group}})),
                   "manifest": (self.manifest, "install.json", self.manifest.read_text())}
        self.link, name, contents = targets[self.metadata]
        (data / name).write_text(contents)
        self.link.parent.mkdir(parents=True, exist_ok=True)
        self.link.unlink(missing_ok=True)
        self.link.symlink_to(self.fixture.cache / "data" / name)
        self.fixture.commit("linked cleanup state")

    def run_metadata(self, outcome):
        self.prepare()
        self.open_workspace()
        assert self.link.is_symlink()
        for path, contents in self.local_original.items():
            if path != self.link:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(contents)
        paused = PausedCheckout(self.fixture)
        self.fixture.env["HIBI_CHECKOUT_EXIT"] = "0" if outcome == "success" else "1"
        try:
            paused.start()
            before = {path: path.read_bytes() for path in [self.installed, self.settings, self.manifest, self.link]}
            self.open_workspace(blocked=True)
            assert self.link.is_symlink()
            assert all(path.read_bytes() == value for path, value in before.items())
            assert_checkout_unchanged(self.fixture)
        finally:
            paused.finish(success=outcome == "success")
        if outcome == "reject":
            assert not self.fixture.cache.exists()
            assert self.link.is_symlink()
            assert all(path.read_bytes() == value for path, value in before.items() if path != self.link)
            if self.metadata == "receipt":
                self.install_without_pending_ownership()
                return
            paused.publish()
        assert_checkout_unchanged(self.fixture)
        self.fixture.sources.write_text("auto_update: false\nsources: []\n")
        self.open_workspace()
        assert not self.installed.exists()
        if self.metadata == "leaf":
            assert (self.fixture.cache / "data/binary").read_text() == CONTENT
        if self.kind == "hook":
            assert json.loads(self.settings.read_text())["hooks"] == {"Stop": [self.user_group]}
        else:
            assert self.component_id not in json.loads(self.manifest.read_text())["components"]

    def install_without_pending_ownership(self):
        source = self.fixture.bundle / "hooks/retired-probe"
        replacement = source.with_name("unrelated-owner")
        source.rename(replacement)
        (replacement / "hook.yaml").write_text("name: retired-probe\nevent: PostToolUse\ntype: command\ntimeout: 17\n")
        binary = replacement / self.installed.name
        binary.write_text("#!/bin/sh\nexit 0\n")
        binary.chmod(0o755)
        terminal(self.fixture.binary, self.fixture.bundle, self.fixture.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"), (ScreenText(b"[1/2] Pane"), b"1lllll2"),
            (ScreenText(b"unrelated-owner"), b"i"), (ScreenText(b"Status refresh complete!"), b"qq"),
        ))
        assert json.loads(self.settings.read_text())["hooks"]["Stop"] == [self.user_group]
