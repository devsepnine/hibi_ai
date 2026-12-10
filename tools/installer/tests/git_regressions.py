import stat
import subprocess

from git_fixtures import GitFixture, PausedGit
from smoke_support import ScreenText, terminal


def first_check_allows_workspace(binary, root):
    fixture = GitFixture(binary, root, "initial-background-check")
    (fixture.remote / "agents/fixture.md").write_text("fixture\n")
    fixture.commit("fixture")
    terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"), (b"Selected Claude Code", b"q"),
    ))
    fixture.sources.write_text(fixture.sources.read_text().replace("false", "true"))
    pause = PausedGit(fixture, "ls-remote")

    def select_while_checking():
        pause.wait()
        return b"\r"

    try:
        output = terminal(binary, fixture.bundle, pause.env, quit_at_picker=True, steps=(
            (b"Select target", select_while_checking), (b"Selected Claude Code", b"q"),
        ))
        assert b"Workspace loading" not in output
        assert not (fixture.cache / "agents/fixture.md").exists()
    finally:
        pause.release()
    fixture.sync()
    pause.entered.unlink()
    pause.released.unlink()
    try:
        terminal(binary, fixture.bundle, pause.env, quit_at_picker=True, steps=(
            (b"Select target", select_while_checking), (b"fixture.md", b"q"),
        ))
    finally:
        pause.release()


def cached_source_allows_an_unrelated_first_check(binary, root):
    cached = GitFixture(binary, root, "cached-inventory")
    fresh = GitFixture(binary, root, "unrelated-check")
    (cached.remote / "agents/cached-inventory.md").write_text("cached\n")
    (fresh.remote / "agents/fresh-inventory.md").write_text("fresh\n")
    cached.commit("cached")
    fresh.commit("fresh")
    cached.sync()
    cached.env.update(GIT_CONFIG_COUNT="2", GIT_CONFIG_KEY_1=f"url.{fresh.remote.as_uri()}.insteadOf",
                      GIT_CONFIG_VALUE_1=fresh.url)
    cached.sources.write_text(f"auto_update: true\nsources:\n  - type: git\n    url: {fresh.url}\n"
                              f"  - type: git\n    url: {cached.url}\n")
    pause = PausedGit(cached, "ls-remote")

    def select_while_checking():
        pause.wait()
        return b"\r"

    try:
        terminal(binary, cached.bundle, pause.env, quit_at_picker=True, steps=(
            (b"Select target", select_while_checking), (b"cached-inventory.md", b"q"),
        ))
    finally:
        pause.release()
    assert (cached.cache / "agents/cached-inventory.md").read_bytes() == b"cached\n"
    assert not (cached.cache_for(fresh.url) / "agents/fresh-inventory.md").exists()


def config_mode_requires_selection(binary, root):
    fixture = GitFixture(binary, root, "claude-config-mode")
    source = fixture.remote / "CLAUDE.md"
    source.write_text("manual selection\n")
    fixture.commit("fixture")
    fixture.sync()
    installed = fixture.home / ".claude/CLAUDE.md"
    installed.parent.mkdir(parents=True)
    installed.write_bytes(source.read_bytes())
    installed.chmod(0o644)

    def open_config(key):
        return terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
            (b"Select target", b"\r"), (b"Selected Claude Code", key),
            (b"CLAUDE.md", b"i"), (ScreenText(b"No items selected"), b"q"),
        ))

    open_config(b"1llllllll2")
    source.chmod(0o755)
    fixture.commit("change mode")
    fixture.sync()
    open_config(b"1llllllll2")
    assert stat.S_IMODE(installed.stat().st_mode) == 0o644
    assert installed.read_bytes() == b"manual selection\n"
    source.chmod(0o644)
    fixture.commit("reset mode")
    fixture.sync()

    def change_mode():
        source.chmod(0o755)
        fixture.commit("change mode while open")
        return b"R"

    terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"), (b"Selected Claude Code", b"1llllllll2"),
        (b"CLAUDE.md", change_mode), (b"Source changes are ready to review", b"i"),
        (ScreenText(b"No items selected"), b"q"),
    ))
    assert stat.S_IMODE(installed.stat().st_mode) == 0o644
    terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"), (b"Selected Claude Code", b"1llllllll2"),
        (b"CLAUDE.md", b" i"), (ScreenText(b"Status refresh complete!"), b"qq"),
    ))
    assert stat.S_IMODE(installed.stat().st_mode) == 0o755


def pager_config_writes(binary, root):
    for phase in ["clone", "update"]:
        for index, pager in enumerate(["-P", "-p", "--no-pager", "--paginate"]):
            for rejected in [False, True]:
                for directory in ["separate", "repeated"]:
                    pager_config_case(binary, root / f"pager-{index}" / directory,
                                      phase, pager, rejected, directory)


def pager_config_case(binary, root, phase, pager, rejected, directory):
    fixture = GitFixture(binary, root / "paths with spaces", f"config-{phase}-{pager}-{rejected}")
    agent = fixture.remote / "agents/fixture.md"
    agent.write_text("before\n")
    fixture.commit("fixture")
    hooks = fixture.root / "hooks"
    hooks.mkdir()
    fixture.git("config", "--global", "core.hooksPath", str(hooks))
    original = (fixture.home / ".gitconfig").read_bytes()
    if phase == "update":
        fixture.sync()
        agent.write_text("after\n")
        fixture.commit("update")
    hook = hooks / ("reference-transaction" if phase == "update" else "post-checkout")
    guard = '[ "$1" = prepared ] || exit 0\n' if phase == "update" else ""
    scope = '--file "$HOME/.gitconfig"' if rejected else "--global"
    chdir = {'separate': '-C "$HOME"',
             'repeated': '-C "$HOME" -C .'}[directory]
    hook.write_text(f'#!/bin/sh\n{guard}git {pager} {chdir} config {scope} fixture.marker changed || exit 2\n'
                    f'exit {1 if rejected else 0}\n')
    hook.chmod(0o755)
    native = fixture.git("clone", "--depth", "1", fixture.url, str(fixture.root / "native"), check=False)
    assert bool(native.returncode) == rejected, native.stderr
    assert fixture.git("config", "--global", "--get", "fixture.marker").stdout.strip() == b"changed"
    (fixture.home / ".gitconfig").write_bytes(original)
    result = subprocess.run([str(binary), "--sync"], cwd=fixture.bundle, env=fixture.env,
                            capture_output=True, timeout=15)
    assert bool(result.returncode) == rejected, result.stdout + result.stderr
    if rejected:
        assert (fixture.home / ".gitconfig").read_bytes() == original
        if phase == "clone":
            assert not (fixture.cache / "agents/fixture.md").exists()
        else:
            assert (fixture.cache / "agents/fixture.md").read_bytes() == b"before\n"
    else:
        assert fixture.git("config", "--global", "--get", "fixture.marker").stdout.strip() == b"changed"
        expected = b"after\n" if phase == "update" else b"before\n"
        assert (fixture.cache / "agents/fixture.md").read_bytes() == expected
