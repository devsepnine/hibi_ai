import os
import hashlib
import json
from pathlib import Path
import signal
import subprocess
import time

from smoke_support import sync_git, git_sync_command, isolated_environment, terminal


class GitPolicyCase:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root

    def run(self):
        self.prepare()
        self.clone_without_global_config()
        self.ignore_overridden_configs()
        self.publish_new_home_config()
        self.honor_relative_hooks()
        self.honor_gitdir_includes()
        self.probe_first_checkout_conditions()
        self.reject_late_includes()
        self.publish_command_include()
        self.publish_multiple_origins()
        self.recover_interrupted_clone()

    def prepare(self):
        self.bundle = self.root / "policy-bundle"
        (self.bundle / "agents").mkdir(parents=True)
        (self.bundle / "settings.json").write_text("{}")
        self.remote = self.root / "policy-remote"
        (self.remote / "agents").mkdir(parents=True)
        (self.remote / "agents" / "fixture.md").write_text("fixture\n")
        self.url = "https://example.invalid/config-policy.git"
        self.home, self.env = self.setup("policy-empty")

    def clone_without_global_config(self):
        self.git("init", "-qb", "main", env=self.env)
        self.git("add", ".", env=self.env)
        self.git("commit", "-qm", "add config policy fixture", env=self.env)
        self.hooks = self.root / "policy-hooks"
        self.hooks.mkdir()
        self.post_checkout = self.hooks / "post-checkout"
        self.post_checkout.write_text("#!/bin/sh\nprintf 'Unexpected hook execution\\n' >&2\nexit 1\n")
        self.post_checkout.chmod(0o755)
        self.git("config", "--global", "core.hooksPath", str(self.hooks), env=self.env)
        no_global = dict(self.env, GIT_CONFIG_GLOBAL="")
        self.git("clone", "--depth", "1", self.url, str(self.root / "native-no-global"), env=no_global)
        sync_git(self.binary, self.bundle, no_global)

    def ignore_overridden_configs(self):
        self.home, self.env = self.setup("policy-override")
        (self.home / ".gitconfig").write_text("not valid git config\n")
        override = self.root / "policy-override-config"
        override.touch()
        sync_git(self.binary, self.bundle, dict(self.env, GIT_CONFIG_GLOBAL=str(override)))
        self.home, self.env = self.setup("policy-system-disabled")
        ignored_system = self.root / "invalid-system-config"
        ignored_system.write_text("not valid git config\n")
        self.no_system = dict(self.env, GIT_CONFIG_SYSTEM=str(ignored_system), GIT_CONFIG_NOSYSTEM="2")
        self.git("clone", "--depth", "1", self.url, str(self.root / "native-no-system"), env=self.no_system)

    def publish_new_home_config(self):
        sync_git(self.binary, self.bundle, self.no_system)
        self.home, self.env = self.setup("policy-dynamic")
        self.xdg = self.home / ".config/git/config"
        self.xdg.parent.mkdir(parents=True)
        self.git("config", "--file", str(self.xdg), "core.hooksPath", str(self.hooks), env=self.env)
        self.post_checkout.write_text(
            '#!/bin/sh\ngit config --file "$HOME/.gitconfig" fixture.created-home retained || exit 2\n'
            '[ "$(git config --global --get fixture.created-home)" = retained ] || exit 3\n'
            '[ "$(git config --get fixture.created-home)" = retained ]\n'
        )
        sync_git(self.binary, self.bundle, self.env)
        assert self.git("config", "--global", "--get", "fixture.created-home", env=self.env).stdout == b"retained\n"

    def honor_relative_hooks(self):
        self.home, self.env = self.setup("policy-relative")
        cache = self.home / ".hibi/cache/git"
        self.relative_hook = cache / "shared-hooks/post-checkout"
        self.relative_hook.parent.mkdir(parents=True)
        self.relative_hook.write_text("#!/bin/sh\nprintf 'Relative hook rejected checkout\\n' >&2\nexit 1\n")
        self.relative_hook.chmod(0o755)
        self.env.update(GIT_CONFIG_COUNT="2", GIT_CONFIG_KEY_1="core.hooksPath",
                   GIT_CONFIG_VALUE_1="../shared-hooks")
        native = self.git("clone", "--depth", "1", self.url, str(cache / "native-relative"), env=self.env, check=False)
        failed = sync_git(self.binary, self.bundle, self.env, success=False)
        assert native.returncode != 0 and b"Relative hook rejected checkout" in native.stderr
        assert b"Relative hook rejected checkout" in failed
        assert list(cache.glob("*/.git")) == [cache / "native-relative/.git"]

    def honor_gitdir_includes(self):
        self.home, self.env = self.setup("policy-gitdir")
        self.key = hashlib.sha256(json.dumps([self.url, None], separators=(",", ":")).encode()).hexdigest()
        self.cache_root = (self.home / ".hibi/cache/git" / self.key).resolve()
        matched = self.root / "policy-matched-config"
        self.git("config", "--file", str(matched), "core.hooksPath", str(self.relative_hook.parent), env=self.env)
        self.git("config", "--global", f"includeIf.gitdir:{self.cache_root / '.git'}.path", str(matched), env=self.env)
        self.rejected_sync(self.env, b"Relative hook rejected checkout")
        assert not self.cache_root.exists()

    def probe_first_checkout_conditions(self):
        self.home, self.env = self.setup("policy-first-probe")
        self.cache_root = (self.home / ".hibi/cache/git" / self.key).resolve()
        sources = self.home / ".hibi/sources.yaml"
        sources.write_text(sources.read_text().replace("auto_update: false", "auto_update: true"))
        matching_config = self.home / "first-clone.gitconfig"
        self.git("config", "--global", f"includeIf.gitdir:{self.cache_root / '.git'}.path", str(matching_config), env=self.env)
        probe_env = dict(self.env, GIT_CONFIG_COUNT="0")
        missing = self.root / "missing-probe-remote"
        self.git("config", "--file", str(matching_config), f"url.{missing.as_uri()}.insteadOf", self.url, env=self.env)
        terminal(self.binary, self.bundle, probe_env, quit_at_picker=True, steps=(
            (b"Could not check source", b"qq"),
        ))
        assert not self.cache_root.exists()
        assert not self.cache_root.with_suffix(".publication-pending").exists()
        matching_config.unlink()
        self.git("config", "--file", str(matching_config), f"url.{self.remote.as_uri()}.insteadOf", self.url, env=self.env)
        terminal(self.binary, self.bundle, probe_env, quit_at_picker=True, steps=(
            (b"Source updates av", b"qq"),
        ))
        assert not self.cache_root.exists()
        assert not self.cache_root.with_suffix(".publication-pending").exists()
        sync_git(self.binary, self.bundle, probe_env)
        sync_git(self.binary, self.bundle, probe_env)
        self.git("config", "--file", str(matching_config), "core.hooksPath", str(self.relative_hook.parent), env=self.env)
        failed = sync_git(self.binary, self.bundle, probe_env, success=False)
        assert b"Relative hook rejected checkout" in failed and b"stale" in failed
        assert (self.cache_root / "agents/fixture.md").read_text() == "fixture\n"

    def reject_late_includes(self):
        self.home, self.env = self.setup("policy-late-includes")
        branch_include = self.root / "late-branch-config"
        remote_include = self.root / "late-remote-config"
        self.git("config", "--file", str(branch_include), "fixture.branch", "before", env=self.env)
        self.git("config", "--file", str(remote_include), "fixture.remote", "before", env=self.env)
        self.git("config", "--global", "includeIf.onbranch:main.path", str(branch_include), env=self.env)
        self.git("config", "--global", f"includeIf.hasconfig:remote.*.url:{self.url}.path", str(remote_include), env=self.env)
        self.git("config", "--global", "core.hooksPath", str(self.hooks), env=self.env)
        self.post_checkout.write_text(
            '#!/bin/sh\n[ "$(git config --get fixture.branch)" = before ] || exit 2\n'
            '[ "$(git config --get fixture.remote)" = before ] || exit 3\n'
            'git config --file "$HIBI_BRANCH_INCLUDE" fixture.branch rejected || exit 4\n'
            'git config --file "$HIBI_REMOTE_INCLUDE" fixture.remote rejected || exit 5\n'
            'mkdir -p "$XDG_CONFIG_HOME/git" || exit 6\n'
            'git config --file "$XDG_CONFIG_HOME/git/config" fixture.xdg rejected || exit 7\n'
            'printf "Late settings were written in the hook\\n" >&2\nexit 1\n'
        )
        branch_before, remote_before = branch_include.read_bytes(), remote_include.read_bytes()
        self.rejected_sync(dict(self.env, HIBI_BRANCH_INCLUDE=str(branch_include), HIBI_REMOTE_INCLUDE=str(remote_include)),
                      b"Late settings were written in the hook")
        assert branch_include.read_bytes() == branch_before
        assert remote_include.read_bytes() == remote_before
        assert not (self.home / ".config/git/config").exists()
        assert not list((self.home / ".hibi/cache/git").glob("*/.git"))

    def publish_command_include(self):
        self.home, self.env = self.setup("policy-command-include")
        command_include = self.home / "command-config"
        self.git("config", "--file", str(command_include), "fixture.command", "before", env=self.env)
        self.git("config", "--file", str(command_include), "core.hooksPath", str(self.hooks), env=self.env)
        self.env.update(GIT_CONFIG_COUNT="2", GIT_CONFIG_KEY_1="include.path",
                   GIT_CONFIG_VALUE_1=str(command_include))
        self.post_checkout.write_text(
            '#!/bin/sh\ngit config --file "$GIT_CONFIG_FIXTURE" fixture.command updated || exit 2\n'
            '[ "$(git config --get fixture.command)" = updated ] || exit 3\n'
            'if [ "$HIBI_REJECT" = 1 ]; then printf "Command include hook rejected checkout\\n" >&2; exit 1; fi\n'
        )
        original = command_include.read_bytes()
        self.env["GIT_CONFIG_FIXTURE"] = str(command_include)
        self.rejected_sync(dict(self.env, HIBI_REJECT="1"), b"Command include hook rejected checkout")
        assert command_include.read_bytes() == original
        assert not list((self.home / ".hibi/cache/git").glob("*/.git"))
        sync_git(self.binary, self.bundle, dict(self.env, HIBI_REJECT="0"))
        assert self.git("config", "--file", str(command_include), "--get", "fixture.command",
                   env=self.env).stdout == b"updated\n"

    def publish_multiple_origins(self):
        self.home, self.env = self.setup("policy-multiple-origins")
        self.xdg = self.home / ".config/git/config"
        self.xdg.parent.mkdir(parents=True)
        self.git("config", "--file", str(self.xdg), "fixture.origin", "xdg", env=self.env)
        self.git("config", "--file", str(self.home / ".gitconfig"), "fixture.origin", "home", env=self.env)
        self.git("config", "--global", "core.hooksPath", str(self.hooks), env=self.env)
        self.post_checkout.write_text(
            '#!/bin/sh\norigins=$(git config --no-includes --show-origin --get-all fixture.origin | cut -f1)\n'
            'xdg=$(printf "%s\\n" "$origins" | head -1)\n'
            'home=$(printf "%s\\n" "$origins" | tail -1)\n'
            'git config --file "${xdg#file:}" fixture.origin xdg-saved || exit 2\n'
            'git config --file "${home#file:}" fixture.origin home-saved\n'
        )
        sync_git(self.binary, self.bundle, self.env)
        assert self.git("config", "--file", str(self.xdg), "--get", "fixture.origin", env=self.env).stdout == b"xdg-saved\n"
        assert self.git("config", "--global", "--get", "fixture.origin", env=self.env).stdout == b"home-saved\n"

    def recover_interrupted_clone(self):
        self.home, self.env = self.setup("policy-interrupted-clone")
        self.git("config", "--global", "core.hooksPath", str(self.hooks), env=self.env)
        interrupted_first_checkout(self.binary, self.bundle, self.env, self.post_checkout, self.home / ".hibi/cache/git" / self.key)

    def setup(self, name):
        home = self.root / name
        settings = home / ".hibi"
        settings.mkdir(parents=True)
        (settings / "sources.yaml").write_text(
            f"auto_update: false\nsources:\n  - type: git\n    url: {self.url}\n"
        )
        env = {key: value for key, value in isolated_environment(home).items() if not key.startswith("GIT_")}
        env.update(GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file",
                   GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
                   GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid",
                   GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
                   GIT_CONFIG_VALUE_0=self.url)
        return home, env

    def git(self, *args, env, cwd=None, check=True):
        cwd = self.remote if cwd is None else cwd
        return subprocess.run(["git", *args], cwd=cwd, env=env, check=check, capture_output=True, timeout=15)

    def rejected_sync(self, env, reason):
        failed = sync_git(self.binary, self.bundle, env, success=False)
        assert reason in failed, failed


def git_first_checkout_config_policy(binary, root):
    GitPolicyCase(binary, root).run()


def interrupted_first_checkout(binary, bundle, env, hook, checkout):
    home = Path(env["HOME"])
    global_config = home / ".gitconfig"
    original = global_config.read_bytes()
    entered = home / "hook-entered"
    release = home / "release-hook"
    marker = checkout.with_suffix(".publication-pending")
    hook.write_text(
        '#!/bin/sh\nmkdir "$HOME/interrupted-hook-owner" 2>/dev/null || exit 0\n'
            'git config --global fixture.interrupted discarded || exit 2\n'
            'printf "%s\\n" "$PPID" > "$HOME/hook-pid"\n'
            'mv "$HOME/hook-pid" "$HOME/hook-entered"\n'
            'while [ ! -e "$HOME/release-hook" ]; do sleep 0.1; done\n'
            'printf "late hook output\\n" > "$HIBI_CHECKOUT_FILE"\n'
    )
    checkout_file = checkout / "agents/fixture.md"
    command = git_sync_command(binary)
    env = dict(env, HIBI_CHECKOUT_FILE=str(checkout_file))
    git_pid = None
    retry = None
    with subprocess.Popen(command, cwd=bundle, env=env, stdout=subprocess.DEVNULL,
                          stderr=subprocess.STDOUT) as sync:
        try:
            deadline = time.monotonic() + 5
            while not entered.exists() and sync.poll() is None and time.monotonic() < deadline:
                time.sleep(0.02)
            assert entered.exists(), "Git clone did not reach the checkout hook"
            git_pid = int(entered.read_text())
            assert marker.is_file() and (checkout / ".git").is_dir()
            hibi_pid = int(subprocess.check_output(["ps", "-p", str(git_pid), "-o", "ppid="]))
            assert hibi_pid > 1 and b"hibi" in subprocess.check_output(["ps", "-p", str(hibi_pid), "-o", "comm="])
            os.kill(hibi_pid, signal.SIGKILL)
            assert sync.wait(timeout=5) != 0
            startup = terminal(binary, bundle, env, quit_at_picker=True)
            assert b"Git sources need an initial sync" in startup
            retry = subprocess.Popen(command, cwd=bundle, env=env, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT)
            try:
                output, _ = retry.communicate(timeout=2)
            except subprocess.TimeoutExpired:
                assert marker.is_file()
            else:
                raise AssertionError(f"Retry exited while the old checkout hook was active: {output!r}")
        finally:
            release.touch()
            if sync.poll() is None:
                sync.kill()
            if git_pid is not None:
                deadline = time.monotonic() + 5
                while subprocess.run(["ps", "-p", str(git_pid), "-o", "pid="],
                                     capture_output=True, timeout=2).stdout.strip():
                    assert time.monotonic() < deadline, "Git did not exit after releasing the hook"
                    time.sleep(0.02)

            if retry is not None:
                with retry:
                    try:
                        output, _ = retry.communicate(timeout=15)
                    except subprocess.TimeoutExpired:
                        retry.kill()
                        retry.communicate()
                        raise
                    assert retry.returncode == 0, output

    assert not marker.exists()
    assert checkout_file.read_text() == "fixture\n"
    assert global_config.read_bytes() == original
