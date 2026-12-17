import stat

from git_fixtures import GitFixture, PausedGit
from smoke_support import sync_git, ScreenText, terminal


def source_layout_validation(binary, root):
    fixture = GitFixture(binary, root, "layout-check")
    skill = fixture.remote / "skills/demo"
    skill.mkdir(parents=True)
    (skill / "SKILL.md").write_text("demo")
    fixture.commit("standard layout")
    fixture.sources.write_text("auto_update: false\nsources: []\n")

    def run(*steps):
        return terminal(binary, fixture.bundle, fixture.env, quit_at_picker=True,
                        size=(40, 150), steps=steps)

    before = fixture.sources.read_bytes()

    def retry_mapping():
        assert fixture.sources.read_bytes() == before
        assert not fixture.cache.exists()
        return b"\r5"

    run((b"Select target", b"Ra1" + fixture.url.encode() + b"\r\rskills\r\r"),
        (b"No standard layout", retry_mapping),
        (b"Resolved sources", b"qq"))
    saved = fixture.sources.read_text()
    assert "map_to: skills" in saved and "root: skills" in saved
    assert (fixture.cache / "skills/demo/SKILL.md").exists()

    fixture.sources.write_text("".join(line for line in saved.splitlines(True)
                                       if not line.strip().startswith("map_to:")))
    failed = sync_git(binary, fixture.bundle, fixture.env, success=False)
    assert failed.count(b"No standard layout") == 1
    assert b"Git sync failed" not in failed and b"stale" not in failed
    assert fixture.cache.name.encode() not in failed

    run((b"Select target", b"Rje\r\r\r\r"),
        (b"No standard layout", b"\r\x7f" + b"\x7f" * 6 + b"\r\r"),
        (b"Resolved sources", b"qq"))
    assert "root:" not in fixture.sources.read_text()
    assert "map_to:" not in fixture.sources.read_text()
    fixture.sync()
    (fixture.remote / "skills").rename(fixture.remote / "custom")
    fixture.commit("remove standard layout")
    failed = sync_git(binary, fixture.bundle, fixture.env, success=False)
    assert b"No standard layout" in failed and b"stale" in failed
    assert b"Git sync failed" not in failed
    assert (fixture.cache / "skills/demo/SKILL.md").exists()

    fixture.remote.rename(fixture.root / "offline")
    offline = sync_git(binary, fixture.bundle, fixture.env, success=False)
    assert b"Git sync failed" in offline and b"stale" in offline
    assert b"No standard layout" not in offline and fixture.cache.name.encode() not in offline

    local = fixture.root / "local"
    (local / "custom/demo").mkdir(parents=True)
    (local / "custom/demo/SKILL.md").write_text("demo")
    run((b"Select target", b"Ra2" + str(local).encode() + b"\rcustom\r\r"),
        (b"No standard layout", b"\r5"),
        (b"Resolved sources", b"qq"))
    saved = fixture.sources.read_text()
    assert saved.count("type: local") == 1
    assert "root: custom" in saved and "map_to: skills" in saved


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
        return b"Rjf"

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
    sync_git(binary, fixture.bundle, fixture.env, success=not rejected)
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
