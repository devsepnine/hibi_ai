from git_fixtures import GitFixture
from smoke_support import cli, sync_git, terminal


def git_checkout_configuration(binary, root):
    fixture = GitFixture(binary, root, "fresh-clone")
    agent = fixture.remote / "agents/fixture.md"
    agent.write_text("before\n")
    fixture.commit("initial")
    fixture.sources.write_text(fixture.sources.read_text() + "  - type: local\n    path: /missing\n")
    cli(binary, ["--sync"], fixture.bundle, fixture.env)
    assert not fixture.cache.exists()
    terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
        (b"Select target", b"jj\r"),
        (b"Sync selected", b"j\r"),
        (b": updated", b"qq"),
    ))
    cached = fixture.cache / "agents/fixture.md"
    cached.write_text("edited cache\n")
    extra = fixture.cache / "untracked"
    extra.touch()
    (fixture.cache / ".git/config").write_text("[broken\n")
    agent.write_text("after\n")
    fixture.commit("replacement")
    cached.parent.chmod(0o555)
    fixture.sync()
    assert not fixture.cache.with_suffix(".previous").exists()
    fixture.sync()
    assert not extra.exists() and cached.read_text() == "after\n"
    check_failed_publication(fixture, cached)
    fixture.remote.rename(fixture.root / "offline")
    output = sync_git(binary, fixture.bundle, fixture.env, success=False)
    assert b"stale" in output and cached.read_text() == "after\n"


def check_failed_publication(fixture, cached):
    agent = fixture.remote / "agents/fixture.md"
    agent.write_text("unpublished\n")
    fixture.commit("candidate")
    hooks = fixture.root / "hooks"
    hooks.mkdir()
    hook = hooks / "post-checkout"
    hook.write_text("#!/bin/sh\ngit config --global fixture.marker changed\n")
    hook.chmod(0o755)
    fixture.git("config", "--global", "core.hooksPath", str(hooks))
    config = fixture.home / ".gitconfig"
    before = config.read_bytes()
    for blocker, message in (
        (fixture.home / ".gitconfig.lock", b"Cannot lock Git configuration"),
        (fixture.cache.with_suffix(".previous"), b"Cannot clear the previous Git cache"),
    ):
        blocker.write_text("occupied")
        output = sync_git(fixture.binary, fixture.bundle, fixture.env, success=False)
        assert message in output and blocker.read_text() == "occupied"
        assert cached.read_text() == "after\n" and config.read_bytes() == before
        blocker.unlink()
