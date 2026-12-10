from pathlib import Path
import shlex
import shutil
import subprocess

from smoke_support import cli, isolated_environment, terminal


class GitScopesCase:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root

    def run(self):
        self.prepare()
        self.reject_first_checkout()
        self.preserve_shared_template()
        self.reject_first_publication()
        self.preserve_environment()
        self.reject_scope_mismatch()
        self.apply_home_filter()
        self.reject_config_write()
        self.publish_symlink_config()
        self.reject_included_write()
        self.publish_origin_writes()
        self.reject_missing_root()
        self.validate_root_alias()

    def prepare(self):
        self.home = self.root / "scopes-home"
        self.config = self.home / ".hibi"
        self.config.mkdir(parents=True)
        self.bundle = self.root / "scopes-bundle"
        (self.bundle / "agents").mkdir(parents=True)
        (self.bundle / "settings.json").write_text("{}")
        self.remote = self.root / "scopes-remote"
        (self.remote / "agents").mkdir(parents=True)
        url = "https://example.invalid/scopes.git"
        (self.config / "sources.yaml").write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {url}\n")
        self.env = {k: v for k, v in isolated_environment(self.home).items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file",
                   GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
                   GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid",
                   GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{self.remote.as_uri()}.insteadOf",
                   GIT_CONFIG_VALUE_0=url)
        self.agent = self.remote / "agents" / "fixture.md"

    def reject_first_checkout(self):
        self.git("init", "-qb", "main")
        self.commit("old\n")
        hooks = self.root / "scopes-hooks"
        hooks.mkdir()
        self.post_checkout = hooks / "post-checkout"
        self.post_checkout.write_text(
            '#!/bin/sh\ngit config --file "$HOME/.gitconfig" fixture.marker recorded || exit 2\nexit 1\n'
        )
        self.post_checkout.chmod(0o755)
        self.git("config", "--global", "core.hooksPath", str(hooks))
        self.global_config = self.home / ".gitconfig"
        self.before = self.global_config.read_bytes()
        self.caches = self.config / "cache" / "git"
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.env,
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"git clone failed (exit 1)" in self.failed.stdout, self.failed.stdout
        assert self.global_config.read_bytes() == self.before and not list(self.caches.glob("*/.git"))

    def preserve_shared_template(self):
        self.template = self.root / "scopes-template"
        self.template.mkdir()
        self.shared_template_config = self.root / "scopes-shared-template-config"
        self.shared_template_config.write_text("[fixture]\n    template = original\n")
        (self.template / "config").symlink_to(self.shared_template_config)
        self.template_before = self.shared_template_config.read_bytes()
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle,
                                env=dict(self.env, GIT_TEMPLATE_DIR=str(self.template)),
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"git clone failed (exit 1)" in self.failed.stdout, self.failed.stdout
        assert self.shared_template_config.read_bytes() == self.template_before
        assert self.global_config.read_bytes() == self.before and not list(self.caches.glob("*/.git"))

    def reject_first_publication(self):
        self.post_checkout.write_text(
            '#!/bin/sh\ngit config --global fixture.marker recorded || exit 1\nchmod 555 "$HIBI_CACHE_PARENT"\n'
        )
        try:
            self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle,
                                    env=dict(self.env, HIBI_CACHE_PARENT=str(self.caches)),
                                    capture_output=True, timeout=15)
            assert self.failed.returncode != 0 and b"Cannot publish the Git cache" in self.failed.stdout, self.failed.stdout
            assert self.global_config.read_bytes() == self.before and not list(self.caches.glob("*/.git"))
        finally:
            self.caches.chmod(0o755)

    def preserve_environment(self):
        self.post_checkout.write_text(
            '#!/bin/sh\n[ "$HOME" = "$HIBI_EXPECTED_HOME" ] || exit 2\n'
            '[ "$XDG_CONFIG_HOME" = "$HIBI_EXPECTED_XDG" ] || exit 2\n'
            '[ "$(git --exec-path)" = "$HIBI_EXPECTED_GIT_EXEC_PATH" ] || exit 2\n'
            'git config --file="$HOME/.gitconfig" fixture.marker recorded\n'
        )
        self.xdg_config = self.home / ".config" / "git" / "config"
        self.xdg_config.parent.mkdir(parents=True)
        self.git("config", "--file", str(self.xdg_config), "fixture.permission", "permitted")
        self.env["HIBI_EXPECTED_HOME"] = str(self.home)
        self.env["HIBI_EXPECTED_XDG"] = self.env["XDG_CONFIG_HOME"]
        self.env["HIBI_EXPECTED_GIT_EXEC_PATH"] = self.git("--exec-path").stdout.decode().strip()
        cli(self.binary, ["--sync"], self.bundle, dict(self.env, GIT_TEMPLATE_DIR=str(self.template)))
        assert self.git("config", "--global", "--get", "fixture.marker").stdout == b"recorded\n"
        self.git("config", "--global", "--unset", "core.hooksPath")
        self.checkout = next(self.caches.glob("*/agents")).parent
        assert not (self.checkout / ".git" / "config").is_symlink()
        assert self.shared_template_config.read_bytes() == self.template_before
        assert self.git("config", "--local", "--get", "fixture.template", cwd=self.checkout).stdout == b"original\n"
        self.old = self.git("rev-parse", "HEAD", cwd=self.checkout).stdout

    def reject_scope_mismatch(self):
        self.reference = self.checkout / ".git" / "hooks" / "reference-transaction"
        self.reference.parent.mkdir(exist_ok=True)
        self.reference.write_text(
            '#!/bin/sh\nif [ "$1" = prepared ]; then '
            '[ "$HOME" = "$HIBI_EXPECTED_HOME" ] || exit 2; '
            '[ "$(git config --no-includes --get fixture.permission)" = permitted ] || exit 2; '
            '[ "$(git config --global --get fixture.permission)" = permitted ] || exit 1; fi\n'
        )
        self.reference.chmod(0o755)
        self.commit("new\n")
        self.native_checkout = self.root / "native-scopes-checkout"
        shutil.copytree(self.checkout, self.native_checkout, symlinks=True)
        native = self.git("fetch", "--depth", "1", "origin", "HEAD", cwd=self.native_checkout, check=False)
        assert native.returncode != 0 and b"reference-transaction hook" in native.stderr
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.env,
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"reference-transaction hook" in self.failed.stdout, self.failed.stdout
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout == self.old
        assert (self.checkout / "agents" / self.agent.name).read_text() == "old\n"

    def apply_home_filter(self):
        self.git("config", "--global", "fixture.permission", "permitted")
        filter_script = self.root / "scopes-filter"
        filter_script.write_text('#!/bin/sh\n[ "$HOME" = "$HIBI_EXPECTED_HOME" ] || exit 2\ncat\n')
        filter_script.chmod(0o755)
        self.git("config", "--global", "filter.fixture-home.smudge", shlex.quote(str(filter_script)))
        self.git("config", "--global", "filter.fixture-home.clean", "cat")
        self.git("config", "--global", "filter.fixture-home.required", "true")
        (self.remote / ".gitattributes").write_text("agents/fixture.md filter=fixture-home\n")
        self.commit("filtered\n")
        self.git("fetch", "--depth", "1", "origin", "HEAD", cwd=self.native_checkout)
        self.git("reset", "--hard", "FETCH_HEAD", cwd=self.native_checkout)
        cli(self.binary, ["--sync"], self.bundle, self.env)
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout != self.old
        assert (self.checkout / "agents" / self.agent.name).read_bytes() == (self.native_checkout / "agents" / self.agent.name).read_bytes()

    def reject_config_write(self):
        self.reference.write_text(
            '#!/bin/sh\nif [ "$1" = prepared ]; then '
            'git config -f "$HOME/.gitconfig" fixture.marker rejected || exit 2; exit 1; fi\n'
        )
        self.before = self.global_config.read_bytes()
        self.old = self.git("rev-parse", "HEAD", cwd=self.checkout).stdout
        self.commit("rejected\n")
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.env,
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"reference-transaction hook" in self.failed.stdout, self.failed.stdout
        assert self.global_config.read_bytes() == self.before
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout == self.old
        assert (self.checkout / "agents" / self.agent.name).read_text() == "filtered\n"

    def publish_symlink_config(self):
        self.reference.unlink()
        (self.remote / ".gitattributes").unlink()
        self.git("rm", ".gitattributes")
        self.post_index = self.reference.with_name("post-index-change")
        self.post_index.write_text("#!/bin/sh\ngit config --global fixture.marker recorded\n")
        self.post_index.chmod(0o755)
        target = self.home / "future-config"
        override = self.home / "config-link"
        override.symlink_to(target)
        self.commit("linked\n")
        cli(self.binary, ["--sync"], self.bundle, dict(self.env, GIT_CONFIG_GLOBAL=str(override)))
        assert override.readlink() == target
        assert self.git("config", "--file", str(target), "--get", "fixture.marker").stdout == b"recorded\n"

    def reject_included_write(self):
        self.included = self.root / "scopes-include"
        self.included.write_text("[fixture]\n    from-included = original\n")
        self.git("config", "--global", "include.path", str(self.included))
        self.reference.write_text(
            '#!/bin/sh\nif [ "$1" = prepared ]; then '
            'git config --file "$HIBI_FIXTURE_INCLUDE" fixture.from-included rejected || exit 2; '
            '[ "$(git config --get fixture.from-included)" = rejected ] || exit 3; '
            'printf "Included change was visible in the hook\\n" >&2; exit 1; fi\n'
        )
        self.reference.chmod(0o755)
        self.old = self.git("rev-parse", "HEAD", cwd=self.checkout).stdout
        self.before = self.included.read_bytes()
        self.commit("include-rejected\n")
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle,
                                env=dict(self.env, HIBI_FIXTURE_INCLUDE=str(self.included)),
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"Included change was visible in the hook" in self.failed.stdout
        assert self.included.read_bytes() == self.before
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout == self.old
        self.reference.unlink()

    def publish_origin_writes(self):
        self.git("config", "--file", str(self.xdg_config), "fixture.raw-source", "before")
        self.post_index.write_text(
            '#!/bin/sh\nfile=$(git config --show-origin --get fixture.from-included | cut -f1)\n'
            'git config --file "${file#file:}" fixture.from-included modified\n'
            'file=$(git config --no-includes --show-origin --get fixture.raw-source | cut -f1)\n'
            'git config --file "${file#file:}" fixture.raw-source retained\n'
        )
        self.commit("included\n")
        cli(self.binary, ["--sync"], self.bundle, self.env)
        assert self.git("config", "--file", str(self.included), "--get", "fixture.from-included").stdout == b"modified\n"
        assert self.git("config", "--file", str(self.xdg_config), "--get", "fixture.raw-source").stdout == b"retained\n"

    def reject_missing_root(self):
        self.sources = self.config / "sources.yaml"
        self.sources.write_text(self.sources.read_text() + "    root: agents\n    map_to: agents\n")
        self.included.write_text("[fixture]\n    from-included = before-rejection\n")
        self.before = self.included.read_bytes()
        self.git("rm", str(self.agent.relative_to(self.remote)))
        self.git("commit", "-qm", "remove the configured source root")
        self.old = self.git("rev-parse", "HEAD", cwd=self.checkout).stdout
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.env,
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"Source path is not an existing directory" in self.failed.stdout
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout == self.old
        assert (self.checkout / "agents" / self.agent.name).read_text() == "included\n"
        assert self.included.read_bytes() == self.before

    def validate_root_alias(self):
        self.agent.parent.mkdir(exist_ok=True)
        self.agent.write_text("valid alias\n")
        (self.remote / "alias").symlink_to(self.checkout / "agents")
        self.git("add", "-A")
        self.git("commit", "-qm", "add an absolute source root alias")
        self.sources.write_text(self.sources.read_text().replace("root: agents", "root: alias"))
        cli(self.binary, ["--sync"], self.bundle, self.env)
        valid_head = self.git("rev-parse", "HEAD", cwd=self.checkout).stdout
        self.git("rm", str(self.agent.relative_to(self.remote)))
        self.git("commit", "-qm", "break the published source alias")
        self.failed = subprocess.run([str(self.binary), "--sync"], cwd=self.bundle, env=self.env,
                                capture_output=True, timeout=15)
        assert self.failed.returncode != 0 and b"Source path is not an existing directory" in self.failed.stdout
        assert self.git("rev-parse", "HEAD", cwd=self.checkout).stdout == valid_head
        assert (self.checkout / "alias" / self.agent.name).read_text() == "valid alias\n"

    def git(self, *args, cwd=None, check=True):
        cwd = self.remote if cwd is None else cwd
        return subprocess.run(["git", *args], cwd=cwd, env=self.env,
                              check=check, capture_output=True, timeout=15)

    def commit(self, content):
        self.agent.write_text(content)
        self.git("add", ".")
        self.git("commit", "-qm", "change checkout fixture")


def git_split_scopes_and_first_failure(binary, root):
    GitScopesCase(binary, root).run()
