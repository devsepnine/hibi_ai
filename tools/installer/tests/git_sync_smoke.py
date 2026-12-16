import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import time

from smoke_support import ScreenText, sync_git, isolated_environment, terminal


class GitSyncCase:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root

    def run(self):
        self.prepare()
        self.clone_without_touching_launcher()
        self.refresh_refs()
        self.inspect_and_apply_updates()
        self.finish_cancelled_replacement()
        self.finish_cancelled_clone()
        self.cancel_waiting_writer()
        self.reuse_offline_legacy()

    def prepare(self):
        self.home = self.root / "git-home"
        self.sources = self.home / ".hibi/sources.yaml"
        self.sources.parent.mkdir(parents=True)
        self.remote = self.root / "git-remote"
        self.remote.mkdir()
        config = self.home / "gitconfig"
        clean = {k: v for k, v in isolated_environment(self.home).items() if not k.startswith("GIT_")}
        self.env = dict(clean, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=str(config),
                   GIT_ALLOW_PROTOCOL="file", GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
                   GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid")
        self.git("init", "-q", "-b", "first")
        for branch in ("first", "second"):
            blob = self.git("hash-object", "-w", "--stdin", data=f"{branch}\n".encode())
            tree = self.git("mktree", data=b"100644 blob " + blob + b"\tAGENTS.md\n")
            revision = self.git("commit-tree", os.fsdecode(tree), "-m", branch)
            self.git("update-ref", f"refs/heads/{branch}", os.fsdecode(revision))
        self.url = "https://example.invalid/hibi-fixture.git"
        self.git("config", "--file", str(config), "clone.defaultRemoteName", "upstream")
        self.launcher = self.root / "launcher"
        self.git("init", "-q", "-b", "main", self.launcher)
        (self.launcher / "agents").mkdir()
        (self.launcher / "settings.json").write_text("{}")
        marker = self.launcher / "AGENTS.md"
        marker.write_text("committed")
        self.git("-C", self.launcher, "add", marker)
        self.git("-C", self.launcher, "commit", "-qm", "launcher")
        marker.write_text("staged")
        self.git("-C", self.launcher, "add", marker)
        marker.write_text("unstaged")
        self.git("-C", self.launcher, "remote", "add", "origin", self.url)
        git_dir = self.launcher / ".git"
        self.sync_env = dict(self.env, GIT_DIR=str(git_dir), GIT_COMMON_DIR=str(git_dir), GIT_WORK_TREE=str(self.launcher),
                        GIT_INDEX_FILE=str(git_dir / "index"), GIT_OBJECT_DIRECTORY=str(git_dir / "objects"),
                        GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
                        GIT_CONFIG_VALUE_0=self.url)

    def clone_without_touching_launcher(self):
        self.original = self.launcher_files()
        self.cache = self.home / ".hibi/cache/git"
        self.git("tag", "first", "refs/heads/second")
        self.git("tag", "lightweight", "refs/heads/first")
        self.git("tag", "-a", "ANNOTATED", "-m", "fixture", "refs/heads/second")
        self.sources.write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {self.url}\n"
                           + "".join(f"  - type: git\n    url: {self.url}\n    branch: {ref}\n"
                                     for ref in ("first", "lightweight", "ANNOTATED")))
        startup = terminal(self.binary, self.launcher, self.sync_env, quit_at_picker=True)
        assert b"Git sources need an initial sync" in startup, startup.decode(errors="replace")
        for row in range(1, 5):
            sync_git(self.binary, self.launcher, self.sync_env, row)
            if row == 1:
                assert not self.checkout("first").exists()
        assert self.launcher_files() == self.original, "Cloning changed the launching repository"

    def refresh_refs(self):
        assert [self.cached(ref) for ref in (None, "first", "lightweight", "ANNOTATED")] == [
            "first", "first", "first", "second"]
        default = self.checkout(None)
        timestamp = default / ".hibi_last_fetch"
        assert timestamp.read_text().isdigit()
        timestamp.unlink()
        timestamp.symlink_to("AGENTS.md")
        include = default / ".git" / "remote.inc"
        for field in ("url", "fetch"):
            key = f"remote.upstream.{field}"
            value = os.fsdecode(self.git("-C", default, "config", "--get", key))
            self.git("config", "--file", include, key, value)
        self.git("-C", default, "config", "--remove-section", "remote.upstream")
        self.git("-C", default, "config", "include.path", include.name)
        self.git("-C", default, "remote", "add", "origin", (self.root / "unrelated-remote").as_uri())
        self.git("-C", default, "remote", "set-url", "--add", "origin", self.url)
        self.git("symbolic-ref", "HEAD", "refs/heads/second")
        self.git("tag", "-f", "lightweight", "refs/heads/second")
        self.git("tag", "-fa", "ANNOTATED", "-m", "updated", "refs/heads/first")
        for row in range(1, 5):
            sync_git(self.binary, self.launcher, self.sync_env, row)
            if row == 1:
                assert self.cached("lightweight") == "first"
        assert self.launcher_files() == self.original, "Refreshing a cache changed the launching repository"
        assert [self.cached(ref) for ref in (None, "first", "lightweight", "ANNOTATED")] == [
            "second", "first", "second", "first"]
        assert not timestamp.is_symlink() and timestamp.read_text().isdigit()

    def inspect_and_apply_updates(self):
        self.configure_refs("lightweight", "ANNOTATED")
        self.git("tag", "-f", "lightweight", "refs/heads/first")
        self.git("tag", "-fa", "ANNOTATED", "-m", "later", "refs/heads/second")
        delayed_check, _, release_check = self.pause_git("ls-remote", self.checkout("ANNOTATED"))
        terminal(self.binary, self.launcher, delayed_check, quit_at_picker=True, steps=(
            (b"Source updates available", b"U"),
            (b"Source update details", release_check),
            (b"ANNOTATED", b"\rq"),
        ))
        assert self.cached("lightweight") == "second", "Checking for updates changed the checkout"
        assert self.cached("ANNOTATED") == "first"
        self.configure_refs("lightweight")
        terminal(self.binary, self.launcher, self.sync_env, quit_at_picker=True, steps=(
            (b"Source updates available", b"Rjf"),
            (b": updated", b"qq"),
        ))
        assert self.cached("lightweight") == "first", "TUI sync did not apply the remote revision"
        self.git("tag", "-f", "lightweight", "refs/heads/second")
        self.delayed_replacement, self.wait_for_replacement, self.release_replacement = self.pause_git("clone", self.launcher)

    def finish_cancelled_replacement(self):
        self.cancellation_marker = ScreenText(b"Cancelled")
        terminal(self.binary, self.launcher, self.delayed_replacement, quit_at_picker=True, steps=(
            (b"Source updates available", b"Rjf"),
            (b"Syncing source...", self.cancel_replacement),
            (ScreenText(b"waiting for the source worker"), self.release_replacement),
            (self.cancellation_marker, b"qq"),
        ))
        assert self.cached("lightweight") == "second", "Cancel returned before the in-flight clone finished"
        self.sources.write_text("auto_update: false\n" + self.sources.read_text())
        self.git("tag", "-f", "lightweight", "refs/heads/first")
        disabled = terminal(self.binary, self.launcher, self.sync_env, quit_at_picker=True)
        assert b"Source updates available" not in disabled
        assert self.cached("lightweight") == "second"

    def finish_cancelled_clone(self):
        self.git("tag", "uncached", "refs/heads/first")
        self.configure_refs("uncached", "ANNOTATED")
        self.sources.write_text("auto_update: false\n" + self.sources.read_text())
        delayed_clone, self.wait_for_clone, release_clone = self.pause_git("clone", self.launcher)
        self.first_sync_notice = b"Git sources need an initial sync"
        terminal(self.binary, self.launcher, delayed_clone, quit_at_picker=True, steps=(
            (self.first_sync_notice, b"Rjf"),
            (b"Syncing source...", self.cancel_clone),
            (ScreenText(b"waiting for the source worker"), release_clone),
            (self.cancellation_marker, b"qq"),
        ))
        assert self.cached("uncached") == "first", "The in-flight clone did not finish"
        assert self.cached("ANNOTATED") == "first", "Cancel started the next source"
        startup = terminal(self.binary, self.launcher, self.sync_env, quit_at_picker=True)
        assert self.first_sync_notice not in startup

    def cancel_waiting_writer(self):
        self.git("tag", "locked", "refs/heads/first")
        self.configure_refs("locked")
        self.sources.write_text("auto_update: false\n" + self.sources.read_text())
        delayed_lock, self.wait_for_lock, release_lock = self.pause_git("--version", self.launcher)
        with self.checkout("locked").with_suffix(".lock").open("w") as holder:
            fcntl.flock(holder, fcntl.LOCK_EX)
            terminal(self.binary, self.launcher, delayed_lock, quit_at_picker=True, steps=(
                (self.first_sync_notice, b"Rjf"),
                (b"Syncing source...", self.cancel_locked_sync),
                (ScreenText(b"waiting for the source worker"), release_lock),
                (self.cancellation_marker, b"qq"),
            ))
            assert not self.checkout("locked").exists(), "Cancelled sync started a checkout"

    def reuse_offline_legacy(self):
        legacy = self.cache.parent / "example.invalid_hibi-fixture"
        self.checkout("first").rename(legacy)
        self.remote.rename(self.root / "unavailable")
        self.sources.write_text(f"sources:\n  - type: git\n    url: {self.url}\n    branch: first\n")
        offline = sync_git(self.binary, self.launcher, self.sync_env, success=False)
        assert b"stale" in offline
        assert (legacy / "AGENTS.md").read_text().strip() == "first"
        assert self.launcher_files() == self.original, "Falling back to a legacy cache changed the launching repository"
        terminal(self.binary, self.launcher, self.sync_env, quit_at_picker=True, steps=(
            (b"Could not check source updates", b"U"),
            (b"Source update details", b"\rq"),
        ))

    def git(self, *arguments, data=None):
        return subprocess.check_output(["git", *arguments], cwd=self.remote, env=self.env, input=data, timeout=15).strip()

    def launcher_files(self):
        return {p.relative_to(self.launcher): p.read_bytes() for p in self.launcher.rglob("*") if p.is_file()}

    def checkout(self, ref):
        key = hashlib.sha256(json.dumps([self.url, ref], separators=(",", ":")).encode()).hexdigest()
        return self.cache / key

    def cached(self, ref):
        return (self.checkout(ref) / "AGENTS.md").read_text().strip()

    def configure_refs(self, *refs):
        self.sources.write_text("sources:\n" + "".join(
            f"  - type: git\n    url: {self.url}\n    branch: {ref}\n" for ref in refs
        ))

    def pause_git(self, command, directory):
        tools = self.root / f"pause-{command}"
        tools = tools.with_name(tools.name + str(time.monotonic_ns()))
        tools.mkdir()
        entered = tools / "entered"
        release = tools / "release"
        git_executable = shutil.which("git", path=self.sync_env["PATH"])
        assert git_executable
        wrapper = tools / "git"
        wrapper.write_text("""#!/bin/sh
if [ "$PWD" = "$HIBI_FIXTURE_GIT_DIR" ]; then
    for arg do
        if [ "$arg" = "$HIBI_FIXTURE_GIT_COMMAND" ]; then
            : > "$HIBI_FIXTURE_GIT_ENTERED"
            remaining=200
            while [ ! -e "$HIBI_FIXTURE_GIT_RELEASE" ]; do
                [ "$remaining" -gt 0 ] || exit 1
                remaining=$((remaining - 1))
                /bin/sleep 0.03
            done
            break
        fi
    done
fi
exec "$HIBI_FIXTURE_REAL_GIT" "$@"
""")
        wrapper.chmod(0o755)

        def wait_for_git():
            deadline = time.monotonic() + 3
            while not entered.exists() and time.monotonic() < deadline:
                time.sleep(.02)
            assert entered.exists(), f"Expected Git to start {command}"

        def release_git():
            wait_for_git()
            release.touch()
            return b""

        return dict(self.sync_env, PATH=os.pathsep.join([str(tools), self.sync_env["PATH"]]),
                    HIBI_FIXTURE_REAL_GIT=git_executable, HIBI_FIXTURE_GIT_DIR=str(directory.resolve()),
                    HIBI_FIXTURE_GIT_COMMAND=command, HIBI_FIXTURE_GIT_ENTERED=str(entered),
                    HIBI_FIXTURE_GIT_RELEASE=str(release)), wait_for_git, release_git

    def cancel_replacement(self):
        self.wait_for_replacement()
        return b"q"

    def cancel_clone(self):
        self.wait_for_clone()
        return b"q"

    def cancel_locked_sync(self):
        self.wait_for_lock()
        return b"q"


def git_source_sync(binary, root):
    GitSyncCase(binary, root).run()
