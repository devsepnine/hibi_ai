import os
from pathlib import Path
import shutil
import subprocess

from smoke_support import cli, isolated_environment, terminal


class GitCheckoutCase:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root

    def run(self):
        self.prepare()
        self.prepare_sparse_checkout()
        self.prepare_hooks()
        self.reject_hook_transaction()
        self.reject_command_include()
        self.prepare_config_writes()
        self.preserve_foreign_lock()
        self.reject_cache_publication()
        self.publish_filters_and_settings()
        self.preserve_attributes_and_links()

    def prepare(self):
        self.home = self.root / "checkout-home"
        self.config = self.home / ".hibi"
        self.config.mkdir(parents=True)
        self.bundle = self.root / "checkout-bundle"
        (self.bundle / "agents").mkdir(parents=True)
        (self.bundle / "settings.json").write_text("{}")
        self.remote = self.root / "checkout-remote"
        (self.remote / "agents").mkdir(parents=True)
        self.template = self.root / "git-template"
        self.template.mkdir()
        self.info = self.root / "shared-git-info"
        self.info.mkdir()
        (self.info / "exclude").touch()
        (self.template / "info").symlink_to(self.info, target_is_directory=True)
        url = "https://example.invalid/checkout.git"
        (self.config / "sources.yaml").write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {url}\n")
        self.env = {k: v for k, v in isolated_environment(self.home).items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_GLOBAL=str(self.home / "gitconfig"), GIT_CONFIG_NOSYSTEM="1",
                   GIT_ALLOW_PROTOCOL="file", GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
                   GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid",
                   GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
                   GIT_CONFIG_VALUE_0=url)

    def prepare_sparse_checkout(self):
        self.agent = self.remote / "agents" / "fixture.md"
        self.agent.write_text("old\n")
        self.skill = self.remote / "skills" / "excluded" / "SKILL.md"
        self.skill.parent.mkdir(parents=True)
        self.skill.write_text("old\n")
        self.moved = self.remote / "agents" / "moved"
        (self.moved / "child").mkdir(parents=True)
        (self.moved / "child" / "fixture.md").write_text("directory before update\n")
        filter_script = self.remote / "z-filter"
        filter_script.write_text("#!/bin/sh\n/usr/bin/sed 's/^new$/transformed/'\n")
        filter_script.chmod(0o755)
        (self.remote / ".gitattributes").write_text("agents/fixture.md filter=hibi-fixture\n")
        self.git("init", "-qb", "main")
        self.git("add", ".")
        self.git("commit", "-qm", "original checkout")
        cli(self.binary, ["--sync"], self.bundle, dict(self.env, GIT_TEMPLATE_DIR=str(self.template)))
        self.checkout = next((self.config / "cache" / "git").glob("*/agents")).parent
        assert (self.checkout / ".git" / "info").is_symlink()
        subprocess.run(["git", "sparse-checkout", "set", "agents"], cwd=self.checkout, env=self.env,
                       check=True, capture_output=True, timeout=15)
        self.excluded = self.checkout / self.skill.relative_to(self.remote)
        assert not self.excluded.exists()
        self.shared_config = self.root / "shared-local-config"
        self.local_config = self.checkout / ".git" / "config"
        self.local_config.rename(self.shared_config)
        self.local_config.symlink_to(self.shared_config)
        self.private_dir = self.checkout / "private-cache-files"
        self.private_dir.mkdir(mode=0o700)
        (self.checkout / ".git").chmod(0o700)
        self.config_paths = [self.checkout / ".git" / name for name in ("config", "config.worktree")]
        self.original_config = [path.read_bytes() if path.is_file() else None for path in self.config_paths]

    def prepare_hooks(self):
        self.original_head = self.cached_head()
        self.fetch_head = self.checkout / ".git" / "FETCH_HEAD"
        self.original_fetch_head = self.fetch_head.read_bytes() if self.fetch_head.is_file() else None
        self.hooks = self.root / "checkout-hooks"
        self.hooks.mkdir()
        other = self.root / "other-checkout"
        other.mkdir()
        subprocess.run(["git", "init", "-q"], cwd=other, env=self.env, check=True, timeout=15)
        hook = self.hooks / "reference-transaction"
        hook.write_text("""#!/bin/sh
if [ "$1" = prepared ] && [ "$(git config --bool hibi-fixture.reject)" = true ]; then
    while read -r old new ref; do
        if [ "$ref" = refs/heads/main ] && [ "$old" != "$new" ]; then exit 1; fi
    done
fi
if [ "$1" = prepared ] && [ "$HIBI_ALLOW_CONFIG_WRITE" = yes ]; then
    git --git-dir="$HIBI_OTHER_GIT" config --get hibi-fixture.reject >/dev/null && exit 1
    [ "$(git --git-dir="$HIBI_OTHER_GIT" config --get-all hibi-fixture.common)" = "common" ] || exit 1
    [ "$(git config --get-all hibi-fixture.order)" = "$(printf 'early\nlate')" ] || exit 1
fi
exit 0
""")
        hook.chmod(0o755)
        post_index = self.hooks / "post-index-change"
        post_index.write_text("""#!/bin/sh
if [ "$(git config --get 'hibi-fixture.command=key.value')" = "command's marker!" ]; then
    cat agents/fixture.md > "$HIBI_HOOK_CONTENT"
fi
if [ "$HIBI_ALLOW_CONFIG_WRITE" = yes ]; then
    git config --local hibi-fixture.hook-written retained
    git config --local hibi-fixture.priority changed
    git config --local --add hibi-fixture.multi hook
    git config --global hibi-fixture.global-written retained
fi
""")
        post_index.chmod(0o755)
        self.observed = self.root / "checkout-hook-content"
        self.env.update(HIBI_HOOK_CONTENT=str(self.observed), HIBI_OTHER_GIT=str(other / ".git"),
                   GIT_CONFIG_COUNT="2", GIT_CONFIG_KEY_1="hibi-fixture.command=key.value",
                   GIT_CONFIG_VALUE_1="command's marker!")

    def reject_hook_transaction(self):
        self.hooks_config = self.root / "checkout-config"
        self.git("config", "--file", str(self.hooks_config), "core.hooksPath", os.path.relpath(self.hooks, self.checkout))
        self.git("config", "--file", str(self.hooks_config), "hibi-fixture.reject", "true")
        self.git("config", "--file", str(self.hooks_config), "hibi-fixture.order", "early")
        nested_config = self.home / "git-includes" / "outer"
        nested_config.parent.mkdir()
        self.git("config", "--file", str(nested_config),
            f"includeIf.gitdir:{(self.checkout / '.git').resolve()}.path", os.path.relpath(self.hooks_config, nested_config.parent))
        self.git("config", "--global", "include.path", str(nested_config.relative_to(self.home)))
        unused_config = self.root / "unused-config-fifo"
        os.mkfifo(unused_config)
        self.git("config", "--global", f"includeIf.gitdir:{self.root / 'unrelated'}/.path", str(unused_config))
        self.git("config", "--global", "hibi-fixture.order", "late")
        self.git("config", "--global", "hibi-fixture.common", "common")
        self.agent.write_text("new\n")
        self.skill.write_text("updated\n")
        self.git("add", ".")
        self.git("commit", "-qm", "updated checkout")
        self.git("config", "--global", "filter.hibi-fixture.smudge", "./z-filter")
        self.git("config", "--global", "filter.hibi-fixture.required", "true")
        self.git("config", "--global", "includeIf.gitdir:/hibi-fixture-unrelated/.path",
            "~hibi-fixture-no-such-user/gitconfig")
        self.global_config = Path(self.env["GIT_CONFIG_GLOBAL"])
        self.baseline_global = self.global_config.read_bytes()
        self.rejected = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle,
                                  env=dict(self.env, HIBI_ALLOW_CONFIG_WRITE="yes"), capture_output=True, timeout=15)
        assert self.rejected.returncode != 0 and b"reference-transaction hook" in self.rejected.stdout, self.rejected.stdout
        assert self.cached_head() == self.original_head
        assert (self.fetch_head.read_bytes() if self.fetch_head.is_file() else None) == self.original_fetch_head
        assert (self.checkout / "agents" / self.agent.name).read_text() == "old\n"
        assert self.local_config.is_symlink() and self.shared_config.read_bytes() == self.original_config[0]
        assert not self.excluded.exists()

    def reject_command_include(self):
        self.git("config", "--global", "--unset-all", "include.path")
        command_env = dict(self.env, GIT_CONFIG_COUNT="3",
                           GIT_CONFIG_KEY_2=f"includeIf.gitdir:{(self.checkout / '.git').resolve()}.path",
                           GIT_CONFIG_VALUE_2=str(self.hooks_config))
        subprocess.run(["git", "--git-dir=.git", "--work-tree=.", "fetch", "--depth", "1", "origin", "HEAD"],
                       cwd=self.checkout, env=command_env, capture_output=True, timeout=15, check=True)
        native = subprocess.run(["git", "--git-dir=.git", "--work-tree=.", "update-ref", "HEAD", "FETCH_HEAD"],
                                cwd=self.checkout, env=command_env, capture_output=True, timeout=15)
        assert native.returncode != 0 and b"reference-transaction hook" in native.stderr
        self.rejected = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=command_env,
                                  capture_output=True, timeout=15)
        assert self.rejected.returncode != 0 and b"reference-transaction hook" in self.rejected.stdout, self.rejected.stdout
        assert self.cached_head() == self.original_head and (self.checkout / "agents" / self.agent.name).read_text() == "old\n"
        self.global_config.write_bytes(self.baseline_global)

    def prepare_config_writes(self):
        self.git("config", "--file", str(self.hooks_config), "hibi-fixture.reject", "false")
        included = self.root / "shared-local-include"
        included.write_text("[hibi-fixture]\n    multi = included\n    priority = included\n")
        self.git("config", "--file", str(self.shared_config), "hibi-fixture.priority", "original")
        self.git("config", "--file", str(self.shared_config), "--add", "include.path", str(included))
        self.baseline_local = self.shared_config.read_bytes()
        self.native_config = self.root / "native-local-config"
        self.native_config.write_bytes(self.baseline_local)
        self.git("config", "--file", str(self.native_config), "hibi-fixture.hook-written", "retained")
        self.git("config", "--file", str(self.native_config), "hibi-fixture.priority", "changed")
        self.git("config", "--file", str(self.native_config), "--add", "hibi-fixture.multi", "hook")
        self.write_env = dict(self.env, HIBI_ALLOW_CONFIG_WRITE="yes")

    def preserve_foreign_lock(self):
        self.lock = self.global_config.with_name(self.global_config.name + ".lock")
        self.lock.write_text("owned by another Git writer\n")
        busy = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.write_env,
                              capture_output=True, timeout=15)
        assert busy.returncode != 0 and b"Cannot lock Git configuration" in busy.stdout, busy.stdout
        assert self.lock.read_text() == "owned by another Git writer\n"
        assert self.shared_config.read_bytes() == self.baseline_local and self.global_config.read_bytes() == self.baseline_global
        assert self.cached_head() == self.original_head
        assert not self.shared_config.with_name(self.shared_config.name + ".lock").exists()
        self.lock.unlink()

    def reject_cache_publication(self):
        blocked_publication = self.checkout.with_suffix(".previous")
        blocked_publication.write_text("publication must fail before replacing the cache\n")
        failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.write_env,
                                capture_output=True, timeout=15)
        assert failed.returncode != 0 and b"Cannot clear the previous Git cache" in failed.stdout, failed.stdout
        assert self.shared_config.read_bytes() == self.baseline_local and self.global_config.read_bytes() == self.baseline_global
        assert self.cached_head() == self.original_head
        assert not self.lock.exists() and not self.shared_config.with_name(self.shared_config.name + ".lock").exists()
        blocked_publication.unlink()
        self.observed.unlink(missing_ok=True)
        cli(self.binary, ["--sync"], self.bundle, self.write_env)

    def publish_filters_and_settings(self):
        assert self.cached_head() != self.original_head
        assert (self.checkout / "agents" / self.agent.name).read_text() == "transformed\n"
        assert self.observed.read_text() == "transformed\n"
        assert not self.excluded.exists()
        assert (self.checkout / ".git" / "info").readlink() == self.info
        assert self.local_config.readlink() == self.shared_config
        assert b"hook-written" in self.shared_config.read_bytes()
        assert b"global-written" in self.global_config.read_bytes()
        for key in ("hibi-fixture.multi", "hibi-fixture.priority"):
            expected = subprocess.check_output(
                ["git", "config", "--file", str(self.native_config), "--includes", "--get-all", key],
                cwd=self.checkout, env=self.env, timeout=15)
            values = subprocess.check_output(["git", "config", "--get-all", key],
                                             cwd=self.checkout, env=self.env, timeout=15)
            assert values == expected, (key, values, expected)
        assert (self.checkout / ".git").stat().st_mode & 0o777 == 0o700
        assert self.private_dir.stat().st_mode & 0o777 == 0o700
        assert self.config_paths[1].read_bytes() == self.original_config[1]

    def preserve_attributes_and_links(self):
        (self.remote / ".gitattributes").write_text("agents/fixture.md eol=crlf\n")
        self.agent.write_text("raw\nnew\n")
        external = self.root / "external-directory"
        (external / "child").mkdir(parents=True)
        external_mode = (external / "child").stat().st_mode
        (self.checkout / "agents" / "moved" / "child").chmod(0o700)
        shutil.rmtree(self.moved)
        self.moved.symlink_to(external, target_is_directory=True)
        self.git("add", "-A")
        self.git("commit", "-qm", "change checkout attributes")
        cli(self.binary, ["--sync"], self.bundle, self.env)
        assert (self.checkout / "agents" / self.agent.name).read_bytes() == b"raw\r\nnew\r\n"
        assert self.observed.read_bytes() == b"raw\r\nnew\r\n"
        assert (self.checkout / "agents" / "moved").readlink() == external
        assert (external / "child").stat().st_mode == external_mode
        assert not self.excluded.exists()

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.remote, env=self.env, check=True, capture_output=True, timeout=15)

    def cached_head(self):
        return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=self.checkout, env=self.env, timeout=15)


def git_checkout_configuration(binary, root):
    GitCheckoutCase(binary, root).run()
