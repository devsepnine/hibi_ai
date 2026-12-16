import json
import os
import shlex
import subprocess
import time

from smoke_support import ScreenText, screen_text, sync_git, git_sync_command, isolated_environment, terminal


class GitRescanCase:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root

    def run(self):
        self.prepare()
        self.read_with_limited_permissions()
        self.preserve_install_selection()
        self.prepare_concurrent_writer()
        self.reject_failed_clone()
        self.reject_concurrent_inventory()
        self.reject_stale_preview_and_install()
        self.prepare_hook()
        self.reject_stale_hook_definition()
        self.preserve_hook_ownership()
        self.reject_invalid_mcp_inventory()
        self.select_only_synced_local_defaults()

    def prepare(self):
        self.home = self.root / "rescan-home"
        self.config = self.home / ".hibi"
        self.config.mkdir(parents=True)
        self.bundle = self.root / "rescan-bundle"
        (self.bundle / "agents").mkdir(parents=True)
        (self.bundle / "settings.json").write_text("{}")
        self.remote = self.root / "rescan-remote"
        (self.remote / "agents").mkdir(parents=True)
        self.agent = self.remote / "agents/removed-by-sync.md"
        self.agent.write_text("---\nname: removed-by-sync\ndescription: Rescan fixture\n---\n")
        self.env = {k: v for k, v in isolated_environment(self.home).items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=str(self.home / "gitconfig"),
                   GIT_ALLOW_PROTOCOL="file", GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
                   GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid")
        self.git("init", "-q", "-b", "main")
        self.git("add", ".")
        self.git("commit", "-qm", "original inventory")
        url = "https://example.invalid/rescan.git"
        (self.config / "sources.yaml").write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {url}\n")
        self.env.update(GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
                   GIT_CONFIG_VALUE_0=url)

    def read_with_limited_permissions(self):
        (self.config / "cache").mkdir(mode=0o555)
        try:
            terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
                (b"Select target", b"\r"),
                (b"Selected Claude Code", b"q"),
            ))
        finally:
            (self.config / "cache").chmod(0o755)
        sync_git(self.binary, self.bundle, self.env)
        cache_lock = next((self.config / "cache" / "git").glob("*.lock"))
        cache_lock.chmod(0o444)
        try:
            terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
                (b"Select target", b"\r"),
                (b"removed-by-sync.md", b"q"),
            ))
        finally:
            cache_lock.chmod(0o644)

    def preserve_install_selection(self):
        self.installed = self.home / ".claude" / "agents" / self.agent.name
        self.installed.parent.mkdir(parents=True)
        self.installed.write_bytes(self.agent.read_bytes())
        self.agent.write_text(self.agent.read_text() + "\nUpdated by Git.\n")
        self.git("add", ".")
        self.git("commit", "-qm", "update installed agent")
        updated = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"removed-by-sync.md", b"Rjf"),
            (b"Source changes are ready to review", b"q"),
        ))
        assert b"Install 1" in updated.split(b"Syncing source...", 1)[1]
        assert b"Updated by Git" not in self.installed.read_bytes()

    def prepare_concurrent_writer(self):
        self.entered = self.root / "clone-entered"
        self.release = self.root / "clone-release"
        filter_script = self.root / "pause-last-agent"
        filter_script.write_text("""#!/bin/sh
if [ "$HIBI_CLONE_FAIL" = yes ]; then exit 1; fi
: > "$HIBI_CLONE_ENTERED"
remaining=400
while [ ! -e "$HIBI_CLONE_RELEASE" ]; do
    [ "$remaining" -gt 0 ] || exit 1
    remaining=$((remaining - 1))
    /bin/sleep 0.03
done
/bin/cat
""")
        filter_script.chmod(0o755)
        for name in ("a-partial", "z-partial"):
            (self.agent.parent / f"{name}.md").write_text(
                f"---\nname: {name}\ndescription: Concurrent clone fixture\n---\n")
        (self.remote / ".gitattributes").write_text("agents/z-partial.md filter=hibi-test-pause\n")
        self.git("add", ".")
        self.git("commit", "-qm", "add two agents with a pause during checkout")
        self.cache = next((self.config / "cache" / "git").glob("*/agents"))
        self.writer = None
        filter_config = self.root / "filter-gitconfig"
        self.git("config", "--file", str(filter_config), "filter.hibi-test-pause.smudge",
            shlex.quote(str(filter_script)))
        self.git("config", "--file", str(filter_config), "filter.hibi-test-pause.required", "true")
        self.writer_env = dict(self.env, GIT_CONFIG_GLOBAL=str(filter_config),
                          HIBI_CLONE_ENTERED=str(self.entered), HIBI_CLONE_RELEASE=str(self.release))

    def reject_failed_clone(self):
        failed_clone = sync_git(self.binary, self.bundle, dict(self.writer_env, HIBI_CLONE_FAIL="yes"), success=False)
        assert b"stale" in failed_clone
        assert not (self.cache / "a-partial.md").exists()
        assert not (self.cache / "z-partial.md").exists()

    def reject_concurrent_inventory(self):
        try:
            cancelled = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
                (b"Select target", b"\r"),
                (b"removed-by-sync.md", lambda: self.start_writer(b"Rjf")),
                (ScreenText(b"[q] Cancel sync"), b"q"),
                (ScreenText(b"Reopen the workspace"), b"qq"),
            ))
            assert b"a-partial.md" not in cancelled
            busy_open = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
                (b"Select target", b"\r"),
                (b"Workspace loading", b"\rq"),
            ))
            assert b"updating the Git cache" in busy_open, busy_open.decode(errors="replace")[-1800:]
            assert b"a-partial.md" not in busy_open
            assert self.writer.poll() is None
        finally:
            self.release.touch()
            if self.writer is not None:
                stdout, stderr = self.writer.communicate(timeout=15)
                assert self.writer.returncode == 0, stdout + stderr
        assert (self.cache / "a-partial.md").is_file() and (self.cache / "z-partial.md").is_file()
        reopened = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", b"q"),
        ))
        assert b"a-partial.md" in reopened

    def reject_stale_preview_and_install(self):
        rejected = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", self.change_git_source_before_install),
            (b"Cannot show Git preview", b"i"),
            (b"Installation stopped before writing files", b"qqq"),
        ))
        assert b"since it was listed" in rejected, rejected.decode(errors="replace")[-2400:]
        assert b"Updated by Git" not in self.installed.read_bytes()
        assert not (self.installed.parent / "a-partial.md").exists()
        assert not (self.installed.parent / "z-partial.md").exists()
        terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", b"i"),
            (b"Status refresh complete!", b"qq"),
        ))
        assert b"Changed after the list was displayed" in self.installed.read_bytes()
        assert (self.installed.parent / "a-partial.md").is_file()
        assert (self.installed.parent / "z-partial.md").is_file()

    def prepare_hook(self):
        self.hook = self.remote / "hooks" / "meta-case"
        self.hook.mkdir(parents=True)
        suffix = "macos" if os.uname().sysname == "Darwin" else "linux"
        executable = self.hook / f"meta-case_{suffix}"
        executable.write_text("#!/bin/sh\nexit 0\n")
        executable.chmod(0o755)
        self.definition = self.hook / "hook.yaml"
        self.definition.write_text("name: meta-case\nevent: PreToolUse\ntype: command\ntimeout: 17\n")
        self.git("add", ".")
        self.git("commit", "-qm", "add Git hook")
        sync_git(self.binary, self.bundle, self.env)

    def reject_stale_hook_definition(self):
        self.settings = self.installed.parent.parent / "settings.json"
        before = self.settings.read_bytes() if self.settings.is_file() else None
        output = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", b"1lllll2"),
            (b"meta-case", self.change_hook_definition),
            (b"Installation stopped before writing files", b"qqq"),
        ))
        assert b"Git hook definition changed" in output
        assert (self.settings.read_bytes() if self.settings.is_file() else None) == before
        terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", b"1lllll2"),
            (b"meta-case", b"i"),
            (b"Status refresh complete!", b"qq"),
        ))
        self.hooks = json.loads(self.settings.read_text())["hooks"]
        assert "PreToolUse" not in self.hooks
        assert self.hooks["PostToolUse"][0]["hooks"][0]["timeout"] == 42
        self.custom = {"matcher": "Read", "hooks": [{"type": "command", "command":
                  self.hooks["PostToolUse"][0]["hooks"][0]["command"], "timeout": 9}]}
        self.hooks["PostToolUse"].append(self.custom)
        self.settings.write_text(json.dumps({"hooks": self.hooks}))

    def preserve_hook_ownership(self):
        self.hooks = self.reinstall_hook("PostToolUse", 63)
        assert self.hooks["PostToolUse"][0]["hooks"][0]["timeout"] == 63
        assert self.hooks["PostToolUse"][1] == self.custom
        self.hooks = self.reinstall_hook("PreToolUse", 84)
        assert self.hooks["PostToolUse"] == [self.custom]
        assert self.hooks["PreToolUse"][0]["hooks"][0]["timeout"] == 84
        renamed = self.hook.with_name("meta-case-renamed")
        self.hook.rename(renamed)
        self.definition = renamed / "hook.yaml"
        self.hooks = self.reinstall_hook("Stop", 92)
        assert "PreToolUse" not in self.hooks
        assert self.hooks["PostToolUse"] == [self.custom]
        assert self.hooks["Stop"][0]["hooks"][0]["timeout"] == 92
        self.hooks["SessionEnd"] = [{"hooks": self.custom["hooks"]}]
        self.settings.write_text(json.dumps({"hooks": self.hooks}))
        assert self.reinstall_hook("SessionEnd", 98) == self.hooks
        user_group = {"hooks": [dict(self.custom["hooks"][0], timeout=99)]}
        self.hooks["SessionEnd"] = [user_group]
        self.settings.write_text(json.dumps({"hooks": self.hooks}))
        self.hooks = self.reinstall_hook("SessionEnd", 99)
        assert "Stop" not in self.hooks and self.hooks["SessionEnd"] == [user_group]
        self.hooks = self.reinstall_hook("Stop", 100)
        assert self.hooks["SessionEnd"] == [user_group]
        assert self.hooks["Stop"][0]["hooks"][0]["timeout"] == 100

    def reject_invalid_mcp_inventory(self):
        self.agent.unlink()
        (self.remote / "mcps").mkdir()
        (self.remote / "mcps/mcps.yaml").write_text("servers: [")
        self.git("add", "-A")
        self.git("commit", "-qm", "remove agent and break MCP rescan")
        config = self.config / "sources.yaml"
        config.write_text(config.read_text().replace("auto_update: false", "auto_update: true"))
        result = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Source updates available", b"\r"),
            (b"removed-by-sync.md", b"Rjf"),
            (ScreenText(b"Reopen the workspace"), b"q"),
            (ScreenText(b"Select target"), b"q"),
        ))
        assert b"Source updates available" not in screen_text(result)
        assert b"Cannot refresh installed content" in result
        assert b"removed-by-sync.md" not in result.split(b"Syncing source...", 1)[1]

    def select_only_synced_local_defaults(self):
        folders = [self.root / name for name in ("local-one", "local-two")]
        for folder in folders:
            (folder / "agents").mkdir(parents=True)
        missing = self.root / "gone-folder"
        (missing / "agents").mkdir(parents=True)
        (self.config / "sources.yaml").write_text(
            f'auto_update: false\nsources:\n  - type: local\n    path: "{missing}"\n'
            + "".join(f'  - type: local\n    path: "{folder}"\n' for folder in [folders[0], *folders]))

        def add_agents():
            missing.rename(self.root / "moved-folder")
            for folder in folders:
                (folder / "agents" / f"{folder.name}.md").write_text("fixture\n")
            return b"Rjjjf"

        result = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"), (b"Selected Claude Code", add_agents),
            (ScreenText(b"[ ] local-two.md"), b"U"),
            (ScreenText(b"Workspace warnings"), b"j" * 10),
            (ScreenText(b"gone-folder"), b"\rq"),
        ))
        assert b"[x] local-one.md" in screen_text(result)

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.remote, env=self.env, check=True, capture_output=True, timeout=15)

    def start_writer(self, key):

        self.writer = subprocess.Popen(
            git_sync_command(self.binary), cwd=self.bundle, env=self.writer_env,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        deadline = time.monotonic() + 5
        while not self.entered.exists() and self.writer.poll() is None and time.monotonic() < deadline:
            time.sleep(.02)
        assert self.entered.exists(), "Git never entered the paused clone"
        assert self.cache.parent.with_suffix(".publication-pending").is_file()
        published = self.cache.parent.with_suffix(".previous") / "agents"
        assert (published / self.agent.name).is_file()
        assert not (published / "a-partial.md").exists() and not (published / "z-partial.md").exists()
        return key

    def change_git_source_before_install(self):
        self.agent.write_text(self.agent.read_text() + "\nChanged after the list was displayed.\n")
        first = self.agent.parent / "a-partial.md"
        first.write_text(first.read_text() + "\nChanged before preview.\n")
        self.git("add", ".")
        self.git("commit", "-qm", "change a file after inventory was displayed")
        sync_git(self.binary, self.bundle, self.env)
        return b"d"

    def change_hook_definition(self):
        self.definition.write_text("name: meta-case\nevent: PostToolUse\ntype: command\ntimeout: 42\n")
        self.git("add", ".")
        self.git("commit", "-qm", "change hook settings without changing the binary")
        sync_git(self.binary, self.bundle, self.env)
        return b"i"

    def reinstall_hook(self, event, timeout):
        self.definition.write_text(
            f"name: meta-case\nevent: {event}\ntype: command\ntimeout: {timeout}\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "revise an installed hook registration")
        sync_git(self.binary, self.bundle, self.env)
        terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"),
            (b"z-partial.md", b"1lllll2"),
            (b"meta-case", b"i"),
            (b"Status refresh complete!", b"qq"),
        ))
        return json.loads(self.settings.read_text())["hooks"]


def failed_source_rescan(binary, root):
    GitRescanCase(binary, root).run()
