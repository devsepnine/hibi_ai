import os
import subprocess
import time

from git_fixtures import GitFixture
from smoke_support import sync_git, git_sync_command, ScreenText, terminal


MCP = ("servers:\n  - name: unpublished-probe\n    description: Linked inventory fixture\n"
       "    command: echo UNPUBLISHED\n    category: test\n")
PLUGIN = ("marketplaces:\n  fixture:\n    source: https://example.invalid/plugins.git\n"
          "    plugins:\n      - name: unpublished-probe\n")
HOOK = "name: unpublished-probe\nevent: PreToolUse\ntype: command\ntimeout: 17\n"


def linked_inventory_never_reads_unpublished_targets(binary, root):
    for kind in ["component", "mcp", "plugin", "hook-definition", "hook-binary",
                 "config", "statusline", "directory", "local", "bundled"]:
        LinkedInventoryCase(binary, root, kind).run()
        print(f"PASS linked inventory: {kind}", flush=True)


class LinkedInventoryCase:
    def __init__(self, binary, root, kind):
        self.binary = binary
        self.kind = kind
        self.a = GitFixture(binary, root, f"linked-{kind}-reader")
        self.b = GitFixture(binary, root, f"linked-{kind}-writer")
        self.target = self.a.cache_for(self.b.url)
        self.writer = None
        self.entered = self.a.root / "entered"
        self.release = self.a.root / "release"
        self.a.env.pop("CLAUDE_CONFIG_DIR", None)
        self.a.env.update(GIT_CONFIG_COUNT="2", GIT_CONFIG_KEY_1=f"url.{self.b.remote.as_uri()}.insteadOf",
                          GIT_CONFIG_VALUE_1=self.b.url)

    def run(self):
        self.prepare_sources()
        self.open_workspace()
        self.prepare_writer()
        try:
            self.wait_for_writer()
            output = terminal(self.binary, self.a.bundle, self.a.env, quit_at_picker=True, steps=(
                (b"Select target", b"\r"), (b"Workspace loading", b"\rq"),
            ))
            assert b"updating the Git cache" in output
            assert b"unpublished-probe" not in output
        finally:
            self.release.touch()
            if self.writer is not None:
                stdout, stderr = self.writer.communicate(timeout=15)
                assert self.writer.returncode != 0, stdout + stderr
        assert not self.target.exists()
        self.open_workspace()
        self.a.env["HIBI_LINKED_EXIT"] = "0"
        sync_git(self.binary, self.a.bundle, self.a.env, self.writer_row)
        self.a.sources.write_text(self.reader_settings)
        self.open_workspace(published=True)

    def prepare_sources(self):
        for fixture in [self.a, self.b]:
            (fixture.remote / "agents/stable.md").write_text("stable\n")
        suffix = "macos" if os.uname().sysname == "Darwin" else "linux"
        executable = f"hooks/unpublished-probe/unpublished-probe_{suffix}"
        scenarios = {
            "component": ("agents/linked-inventory.md", "published component\n", 0, b"linked-inventory.md"),
            "mcp": ("mcps/mcps.yaml", MCP, 9, b"unpublished-probe"),
            "plugin": ("plugins/plugins.yaml", PLUGIN, 10, b"unpublished-probe"),
            "hook-definition": ("hooks/unpublished-probe/hook.yaml", HOOK, 5, b"unpublished-probe"),
            "hook-binary": (executable, "#!/bin/sh\nexit 0\n", 5, b"unpublished-probe"),
            "config": ("CLAUDE.md", "published config\n", 8, b"CLAUDE.md"),
            "statusline": (f"statusline/statusline_{suffix}", "#!/bin/sh\nexit 0\n", 7, f"statusline_{suffix}".encode()),
        }
        source_kind = self.kind if self.kind in ["local", "bundled"] else "git"
        key = "mcp" if self.kind in ["directory", "local", "bundled"] else self.kind
        name, content, self.tab, self.marker = scenarios[key]
        self.populate_hook(executable)
        target_file = self.b.remote / name
        target_file.parent.mkdir(parents=True, exist_ok=True)
        target_file.write_text(content)
        target_file.chmod(0o755)
        source = self.a.bundle if source_kind == "bundled" else self.a.remote
        link = source / ("mcps" if self.kind == "directory" else name)
        link.parent.mkdir(parents=True, exist_ok=True)
        link.symlink_to(self.target / ("mcps" if self.kind == "directory" else name))
        self.a.commit("linked reader")
        self.b.commit("linked writer")
        self.reader_settings = {
            "git": f"auto_update: false\nsources:\n  - type: git\n    url: {self.a.url}\n",
            "local": f"auto_update: false\nsources:\n  - type: local\n    path: {self.a.remote}\n",
            "bundled": "auto_update: false\nsources: []\n",
        }[source_kind]
        self.a.sources.write_text(self.reader_settings)
        self.writer_row = 1 if source_kind == "bundled" else 2
        if source_kind == "git":
            self.a.sync()

    def populate_hook(self, executable):
        if self.kind not in ["hook-definition", "hook-binary"]:
            return
        for fixture in [self.a, self.b]:
            folder = fixture.remote / "hooks/unpublished-probe"
            folder.mkdir(parents=True)
            if self.kind != "hook-definition" or fixture == self.b:
                (folder / "hook.yaml").write_text(HOOK)
            if self.kind != "hook-binary" or fixture == self.b:
                binary = fixture.remote / executable
                binary.write_text("#!/bin/sh\nexit 0\n")
                binary.chmod(0o755)

    def prepare_writer(self):
        hooks = self.a.root / "hooks"
        hooks.mkdir()
        hook = hooks / "post-checkout"
        hook.write_text('''#!/bin/sh
: > "$HIBI_LINKED_ENTERED"
remaining=500
while [ ! -e "$HIBI_LINKED_RELEASE" ]; do
    [ "$remaining" -gt 0 ] || exit 2
    remaining=$((remaining - 1))
    /bin/sleep 0.02
done
exit "$HIBI_LINKED_EXIT"
''')
        hook.chmod(0o755)
        include = self.a.root / "writer-config"
        self.a.git("config", "--file", str(include), "core.hooksPath", str(hooks))
        self.a.git("config", "--global", f"includeIf.gitdir:{(self.target / '.git').resolve()}.path", str(include))
        self.a.sources.write_text(self.reader_settings + f"  - type: git\n    url: {self.b.url}\n"
                                  if "sources: []" not in self.reader_settings
                                  else f"auto_update: false\nsources:\n  - type: git\n    url: {self.b.url}\n")
        self.a.env.update(HIBI_LINKED_ENTERED=str(self.entered), HIBI_LINKED_RELEASE=str(self.release),
                          HIBI_LINKED_EXIT="1")
        self.writer = subprocess.Popen(git_sync_command(self.binary, self.writer_row), cwd=self.a.bundle,
                                       env=self.a.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def wait_for_writer(self):
        deadline = time.monotonic() + 5
        while not self.entered.exists() and self.writer.poll() is None and time.monotonic() < deadline:
            time.sleep(.02)
        assert self.entered.exists(), "Writer never entered the first checkout hook"
        assert self.target.with_suffix(".publication-pending").is_file()

    def open_workspace(self, published=False):
        steps = [(b"Select target", b"\r")]
        if published:
            steps += [(b"Selected Claude Code", b"1" + b"l" * self.tab + b"2"), (ScreenText(self.marker), b"q")]
        else:
            steps += [(b"Selected Claude Code", b"q")]
        terminal(self.binary, self.a.bundle, self.a.env, quit_at_picker=True, steps=steps)
