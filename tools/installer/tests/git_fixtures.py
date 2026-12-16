"""Git fixtures use local transports so smoke probes never contact a live remote."""

import hashlib
import json
import os
import shutil
import subprocess
import time

from smoke_support import sync_git, git_sync_command, ScreenText, isolated_environment, terminal


class GitFixture:
    def __init__(self, binary, root, name):
        self.binary = binary
        self.root = root / name
        self.home = self.root / "home"
        self.sources = self.home / ".hibi/sources.yaml"
        self.sources.parent.mkdir(parents=True)
        self.bundle = self.root / "bundle"
        (self.bundle / "agents").mkdir(parents=True)
        (self.bundle / "settings.json").write_text("{}")
        self.remote = self.root / "remote"
        (self.remote / "agents").mkdir(parents=True)
        self.url = f"https://example.invalid/{name}.git"
        self.sources.write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {self.url}\n")
        self.env = {k: v for k, v in isolated_environment(self.home).items() if not k.startswith("GIT_")}
        self.env.update(
            GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file",
            GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
            GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid",
            GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
            GIT_CONFIG_VALUE_0=self.url,
        )
        self.git("init", "-q", "-b", "main")

    @property
    def cache(self):
        return self.cache_for(self.url)

    def cache_for(self, url):
        key = hashlib.sha256(json.dumps([url, None], separators=(",", ":")).encode()).hexdigest()
        return self.home / ".hibi/cache/git" / key

    def git(self, *args, check=True):
        return subprocess.run(["git", *args], cwd=self.remote, env=self.env,
                              capture_output=True, timeout=15, check=check)

    def commit(self, message):
        self.git("-c", "core.hooksPath=/dev/null", "add", "-A")
        self.git("-c", "core.hooksPath=/dev/null", "commit", "-qm", message)

    def sync(self):
        return sync_git(self.binary, self.bundle, self.env)

    def workspace(self, blocked=False):
        steps = [(b"Select target", b"\r")]
        steps += [(b"Workspace loading", b"\rq")] if blocked else [(ScreenText(b"[1/2] Pane"), b"q")]
        output = terminal(self.binary, self.bundle, self.env, quit_at_picker=True, steps=steps)
        if blocked:
            assert b"Git cache" in output
        return output


class PausedGit:
    def __init__(self, fixture, command):
        tools = fixture.root / f"pause-{command}"
        tools.mkdir()
        self.entered = tools / "entered"
        self.released = tools / "released"
        wrapper = tools / "git"
        wrapper.write_text('''#!/bin/sh
for arg do
    if [ "$arg" = "$HIBI_FIXTURE_PAUSE_COMMAND" ]; then
        : > "$HIBI_FIXTURE_PAUSE_ENTERED"
        remaining=500
        while [ ! -e "$HIBI_FIXTURE_PAUSE_RELEASED" ]; do
            [ "$remaining" -gt 0 ] || exit 1
            remaining=$((remaining - 1))
            /bin/sleep 0.02
        done
        break
    fi
done
exec "$HIBI_FIXTURE_NATIVE_GIT" "$@"
''')
        wrapper.chmod(0o755)
        self.env = dict(fixture.env, PATH=str(tools) + os.pathsep + fixture.env["PATH"],
                        HIBI_FIXTURE_PAUSE_COMMAND=command,
                        HIBI_FIXTURE_PAUSE_ENTERED=str(self.entered),
                        HIBI_FIXTURE_PAUSE_RELEASED=str(self.released),
                        HIBI_FIXTURE_NATIVE_GIT=shutil.which("git", path=fixture.env["PATH"]))

    def wait(self):
        deadline = time.monotonic() + 5
        while not self.entered.exists() and time.monotonic() < deadline:
            time.sleep(.02)
        assert self.entered.exists(), "Git never reached the paused command"

    def release(self):
        self.released.touch()


class PausedCheckout:
    def __init__(self, fixture):
        self.fixture = fixture
        hooks = fixture.root / "checkout-hooks"
        hooks.mkdir()
        self.entered = hooks / "entered"
        self.released = hooks / "released"
        hook = hooks / "post-checkout"
        hook.write_text('''#!/bin/sh
: > "$HIBI_CHECKOUT_ENTERED"
remaining=500
while [ ! -e "$HIBI_CHECKOUT_RELEASED" ]; do
    [ "$remaining" -gt 0 ] || exit 2
    remaining=$((remaining - 1))
    /bin/sleep 0.02
done
exit "$HIBI_CHECKOUT_EXIT"
''')
        hook.chmod(0o755)
        fixture.git("config", "--global", "core.hooksPath", str(hooks))
        fixture.env.update(HIBI_CHECKOUT_ENTERED=str(self.entered),
                           HIBI_CHECKOUT_RELEASED=str(self.released), HIBI_CHECKOUT_EXIT="1")
        self.writer = None

    def start(self):
        fixture = self.fixture
        self.writer = subprocess.Popen(git_sync_command(fixture.binary), cwd=fixture.bundle,
                                       env=fixture.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        deadline = time.monotonic() + 5
        while not self.entered.exists() and self.writer.poll() is None and time.monotonic() < deadline:
            time.sleep(.02)
        assert self.entered.exists(), "Writer never entered the checkout hook"
        assert fixture.cache.with_suffix(".publication-pending").is_file()

    def reject(self):
        self.finish(success=False)
        assert not self.fixture.cache.exists()

    def finish(self, success):
        self.released.touch()
        if self.writer is not None:
            stdout, stderr = self.writer.communicate(timeout=15)
            assert (self.writer.returncode == 0) == success, stdout + stderr

    def publish(self):
        self.fixture.env["HIBI_CHECKOUT_EXIT"] = "0"
        self.fixture.sync()
