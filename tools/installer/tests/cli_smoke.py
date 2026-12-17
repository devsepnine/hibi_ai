#!/usr/bin/env python3
"""Check headless CLI flags and terminal cleanup using isolated Unix PTYs.

Uses Python's standard library only. Every invocation gets a temporary HOME.
Example: python tools/installer/tests/cli_smoke.py --binary tools/installer/target/release/hibi
"""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from smoke_support import sync_git, cli, isolated_environment, terminal
from git_sync_smoke import git_source_sync
from git_checkout_smoke import git_checkout_configuration
from git_scopes_smoke import git_split_scopes_and_first_failure
from git_policy_smoke import git_first_checkout_config_policy
from git_rescan_smoke import failed_source_rescan
from git_regressions import (cached_source_allows_an_unrelated_first_check,
                             config_mode_requires_selection, first_check_allows_workspace,
                             pager_config_writes, source_layout_validation)
from git_inventory_smoke import linked_inventory_never_reads_unpublished_targets
from git_cleanup_smoke import cleanup_preserves_files_from_unpublished_sources
from git_ignored_smoke import ignored_links_allow_workspace_during_checkout
from git_destination_smoke import cleanup_locks_destinations_and_metadata


def mcp_scope_notice(binary, root):
    home = root / "scope-home"
    config = home / ".hibi"
    config.mkdir(parents=True)
    (config / "sources.yaml").write_text("auto_update: false\nsources: []\n")
    bundle = root / "scope-bundle"
    (bundle / "agents").mkdir(parents=True)
    (bundle / "mcps").mkdir()
    (bundle / "settings.json").write_text("{}")
    (bundle / "mcps/mcps.yaml").write_text(
        "servers:\n  - name: review-demo\n    description: Scope fixture\n"
        "    command: echo probe\n    category: test\n")
    registration = "mcps/review-demo"
    (bundle / "catalog-base.json").write_text(json.dumps({
        "schema": 1, "generation": 2, "commit": "current", "minimum_installer": "2.5.0",
        "content_sha256": "", "items": {}, "registrations": {registration: "new"},
    }))
    (config / "content.claude.json").write_text(json.dumps({
        f"{registration}/user": {"generation": 1, "commit": "old", "digest": "old", "local": None},
    }))
    (home / ".claude.json").write_text(json.dumps({
        "mcpServers": {"review-demo": {"type": "stdio", "command": "echo"}},
    }))
    env = isolated_environment(home)
    env.pop("CLAUDE_CONFIG_DIR", None)
    offer = b"Content updates (1): mcps/review-demo"
    project_form = b"Local Scope - Project Path"
    output = terminal(binary, bundle, env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"),
        (offer, b"1" + b"l" * 9 + b"2o"),
        (project_form, b"\r"),
        (b"MCP scope: local", b"q"),
    ))
    assert offer not in output.split(project_form, 1)[1], "Project scope showed the user MCP update"


def tui_sync_result_details(binary, root):
    home = root / "result-home"
    config = home / ".hibi"
    config.mkdir(parents=True)
    bundle = root / "result-bundle"
    (bundle / "agents").mkdir(parents=True)
    (bundle / "settings.json").write_text("{}")
    missing = root.joinpath(*(["missing" * 18] * 8), "END_OF_SOURCE_PATH" * 3)
    (config / "sources.yaml").write_text(
        f'auto_update: false\nsources:\n  - type: local\n    path: "{missing}"\n')
    output = terminal(binary, bundle, isolated_environment(home), quit_at_picker=True, steps=(
        (b"Select target", b"Rjf"),
        (b"Local source directory does not exist", b"i"),
        (b"Source sync result", b"j" * 20),
        (b"END_OF_SOURCE_PATH", b"\rqq"),
    ))
    footer = output.split(b"Source sync result", 1)[0]
    assert b"[i]Result details" in footer and b"END_OF_SOURCE_PATH" not in footer

    (config / "sources.yaml").write_text("auto_update: false\nsources: []\n")
    output = terminal(binary, bundle, isolated_environment(home), quit_at_picker=True, steps=(
        (b"Select target", b"Rf"),
        (b"[i]Result details", b"i"),
        (b"Source sync result", b"\rqq"),
    ))
    assert b"bundled: local" in output.split(b"Source sync result", 1)[1]

    paths = [root / f"missing-source-{index}" for index in range(16)]
    paths.append(root / "VISIBLELASTROW")
    (config / "sources.yaml").write_text("auto_update: false\nsources:\n" + "".join(
        f'  - type: local\n    path: "{path}"\n' for path in paths))
    terminal(binary, bundle, isolated_environment(home), quit_at_picker=True, size=(24, 120), steps=(
        (b"Select target", b"Rjf"),
        (b"[i]Result details", b"j" * 17),
        (b"VISIBLELASTROW", b"qq"),
    ))
    paths = [*paths[:5], Path("/dev/null/ZZZZZZZZZZZZ")]
    (config / "sources.yaml").write_text("auto_update: false\nsources:\n" + "".join(
        f'  - type: local\n    path: "{path}"\n' for path in paths))
    terminal(binary, bundle, isolated_environment(home), quit_at_picker=True, size=(24, 120), steps=(
        (b"Select target", b"\r"),
        (b"Selected Claude Code", b"R" + b"j" * 6 + b"f"),
        (b"Source sync errors", b"U"),
        (b"Source update details", b"j" * 40),
        (b"ZZZZZZZZZZZZ", b"\rqq"),
    ))


def git_mode_only_update(binary, root):
    home = root / "mode-home"
    config = home / ".hibi"
    config.mkdir(parents=True)
    bundle = root / "mode-bundle"
    remote = root / "mode-remote"
    for path in (bundle, remote):
        (path / "agents").mkdir(parents=True)
    (bundle / "settings.json").write_text("{}")
    path = remote / "agents" / "mode-probe.md"
    path.write_text("---\nname: mode-probe\ndescription: Executable mode fixture\n---\n")
    path.chmod(0o644)
    url = "https://example.invalid/mode.git"
    (config / "sources.yaml").write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {url}\n")
    env = isolated_environment(home)
    env.pop("CLAUDE_CONFIG_DIR", None)
    env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=str(home / "gitconfig"),
               GIT_ALLOW_PROTOCOL="file", GIT_CONFIG_COUNT="1",
               GIT_CONFIG_KEY_0=f"url.{remote.as_uri()}.insteadOf", GIT_CONFIG_VALUE_0=url,
               GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
               GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid")

    def git(*args):
        subprocess.run(["git", *args], cwd=remote, env=env, check=True, capture_output=True, timeout=15)

    git("init", "-qb", "main")
    git("add", ".")
    git("commit", "-qm", "regular file")
    sync_git(binary, bundle, env)
    terminal(binary, bundle, env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"),
        (b"mode-probe.md", b"i"),
        (b"Status refresh complete!", b"qq"),
    ))
    installed = home / ".claude" / "agents" / path.name
    assert installed.stat().st_mode & 0o111 == 0
    path.chmod(0o755)
    git("add", ".")
    git("commit", "-qm", "change only the executable bit")
    output = terminal(binary, bundle, env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"),
        (b"mode-probe.md", b"Rjf"),
        (b"Source changes are ready to review", b"d"),
        (b"Executable permission bits", b"qqq"),
    ))
    assert b"(identical)" not in output.split(b"Executable permission bits", 1)[1]
    assert installed.stat().st_mode & 0o111 == 0
    terminal(binary, bundle, env, quit_at_picker=True, steps=(
        (b"Select target", b"\r"),
        (b"mode-probe.md", b"i"),
        (b"Status refresh complete!", b"qq"),
    ))
    assert installed.stat().st_mode & 0o111 == 0o111


def check_linux_menu_upgrade(binary, root):
    home = root / "menu home"
    prefix = home / ".local"
    bundle = prefix / "lib/hibi-ai"
    bundle.mkdir(parents=True)
    exe = bundle / "hibi"
    shutil.copy2(binary, exe)
    (bundle / "agents").mkdir()
    (bundle / "settings.json").write_text("{}")
    link = prefix / "bin/hibi"
    link.parent.mkdir()
    link.symlink_to(exe)
    env = isolated_environment(home)
    apps = Path(env["XDG_DATA_HOME"]) / "applications"
    installer = Path(__file__).resolve().parents[1]
    entry = apps / "hibi.desktop"
    template = (installer / "hibi.desktop").read_text()
    (bundle / "hibi.desktop").write_text(template.replace("Terminal=true", "Terminal=false"))
    subprocess.run(["sh", installer / "register-linux-menu.sh", link, bundle, apps],
                   env=env, check=True)
    old = entry.read_text()
    assert "Terminal=false" in old
    emulator = root / "xdg-terminal-exec"
    emulator.write_text('#!/bin/sh\n[ "$#" = 1 ] && printf "%s" "$1"\n')
    emulator.chmod(0o755)
    env.update(DISPLAY=":1", PATH=str(root))

    def launch(*args):
        return subprocess.run([link, *args], cwd=root, env=env, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=10)

    assert launch("--version").returncode == 0 and entry.read_text() == old
    result = launch()
    assert result.returncode == 0 and result.stdout == os.fsencode(exe), result
    terminal(os.fsdecode(result.stdout), root, env, quit_at_picker=True)
    updated = old.replace("Terminal=false", "Terminal=true")
    assert entry.read_text() == updated
    assert launch().returncode != 0 and entry.read_text() == updated
    entry.write_text(old)
    terminal(link, root, env, quit_at_picker=True)
    assert entry.read_text() == updated
    for other in (old.replace("X-Hibi-Managed=true", ""), old.replace("TryExec=", "TryExec=/other")):
        entry.write_text(other)
        assert launch().returncode != 0 and entry.read_text() == other
    entry.unlink()
    custom = root / "custom.desktop"
    custom.write_text(old)
    entry.symlink_to(custom)
    assert launch().returncode != 0 and entry.is_symlink() and custom.read_text() == old


def check_headless_commands(copied, isolated, env, results):
    for name, arguments, expected in (
        ("help_without_display", ["--help"], b"Usage: hibi"),
        ("version_without_display", ["--version"], b"hibi "),
        ("help_precedes_sync", ["--sync", "--help"], b"Usage: hibi"),
        ("version_precedes_sync", ["--sync", "--version"], b"hibi "),
    ):
        output = cli(copied, arguments, isolated, env)
        assert expected in output, output.decode(errors="replace")
        if arguments == ["--help"]:
            assert b"launch the terminal installer" in output
            assert b"Sync only the bundled library" in output
            assert b"--tui" not in output
        if "precedes" in name:
            assert b"Syncing bundled content" not in output
        results.append({"test": name, "status": "passed"})
    cache = Path(env["HOME"]) / ".hibi/cache/bundled"
    cache.mkdir(parents=True)
    for args in (["--tui"], ["--tui", "--sync"], ["--sync", "--tui"], ["--sync", "--dry-run"], ["--sync", "all"], ["--sync", "1"]):
        result = subprocess.run(
            [copied, *args], cwd=Path(__file__).resolve().parents[3], env=env,
            stdin=subprocess.DEVNULL, capture_output=True, timeout=15,
        )
        assert result.returncode != 0 and b"Unknown argument:" in result.stderr, result
        assert cache.exists() and b"Syncing bundled content" not in result.stdout
    results.append({"test": "unknown_options_never_start_sync", "status": "passed"})
    result = subprocess.run(
        [str(copied)], cwd=isolated, env=env, stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=15, check=False,
    )
    assert result.returncode != 0
    assert b"interactive terminal" in result.stdout, result.stdout
    results.append({"test": "no_terminal_reports_error", "status": "passed"})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--artifacts", type=Path)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    repository = Path(__file__).resolve().parents[3]
    results = []
    with tempfile.TemporaryDirectory(prefix="hibi-cli-smoke-") as directory:
        root = Path(directory)
        if os.uname().sysname == "Linux":
            check_linux_menu_upgrade(binary, root)
            results.append({"test": "linux_menu_upgrade", "status": "passed"})
        home = root / "home"
        home.mkdir()
        isolated = root / "isolated"
        isolated.mkdir()
        copied = isolated / "hibi"
        shutil.copy2(binary, copied)
        env = isolated_environment(home)
        check_headless_commands(copied, isolated, env, results)
        output = cli(copied, ["--sync"], repository, env)
        assert b"bundled: local" in output, output.decode(errors="replace")
        results.append({"test": "sync_with_isolated_home", "status": "passed"})
        sources = home / ".hibi/sources.yaml"
        sources.parent.mkdir(exist_ok=True)
        sources.write_text(f'sources:\n  - type: local\n    path: "{root / "missing-source"}"\n')
        output = cli(copied, ["--sync"], repository, env)
        assert b"bundled: local" in output and b"missing-source" not in output
        sources.unlink()
        results.append({"test": "sync_ignores_custom_sources", "status": "passed"})
        source_layout_validation(copied, root)
        results.append({"test": "source_layout_validation", "status": "passed"})
        git_source_sync(copied, root)
        git_checkout_configuration(copied, root)
        git_split_scopes_and_first_failure(copied, root)
        git_first_checkout_config_policy(copied, root)
        failed_source_rescan(copied, root)
        mcp_scope_notice(copied, root)
        tui_sync_result_details(copied, root)
        git_mode_only_update(copied, root)
        first_check_allows_workspace(copied, root)
        cached_source_allows_an_unrelated_first_check(copied, root)
        pager_config_writes(copied, root)
        config_mode_requires_selection(copied, root)
        linked_inventory_never_reads_unpublished_targets(copied, root)
        cleanup_preserves_files_from_unpublished_sources(copied, root)
        ignored_links_allow_workspace_during_checkout(copied, root)
        cleanup_locks_destinations_and_metadata(copied, root)
        results.append({"test": "git_sync_and_tui_update_notice_lifecycle", "status": "passed"})
        results.append({"test": "git_replaces_broken_cache_and_keeps_last_good_clone", "status": "passed"})
        results.append({"test": "git_sync_preserves_config_scopes_and_failed_first_checkout", "status": "passed"})
        results.append({"test": "git_first_checkout_honors_config_scope_and_relative_hooks", "status": "passed"})
        results.append({"test": "tui_sync_update_and_concurrent_cancel_recovery", "status": "passed"})
        results.append({"test": "tui_mcp_scope_refreshes_update_notice", "status": "passed"})
        results.append({"test": "tui_sync_result_shows_the_entire_error", "status": "passed"})
        results.append({"test": "git_sync_reviews_and_installs_executable_mode_changes", "status": "passed"})
        results.append({"test": "first_git_check_allows_workspace", "status": "passed"})
        results.append({"test": "cached_source_allows_unrelated_first_check", "status": "passed"})
        results.append({"test": "pager_config_writes_commit_and_rollback", "status": "passed"})
        results.append({"test": "claude_config_mode_requires_selection", "status": "passed"})
        results.append({"test": "linked_inventory_never_reads_unpublished_targets", "status": "passed"})
        results.append({"test": "cleanup_preserves_files_from_unpublished_sources", "status": "passed"})
        results.append({"test": "ignored_links_allow_workspace_during_checkout", "status": "passed"})
        results.append({"test": "cleanup_locks_destinations_and_metadata", "status": "passed"})
        failure = terminal(copied, isolated, env)
        results.append({"test": "tui_initialization_failure_restores_terminal", "status": "passed"})
        success = terminal(copied, repository, env, quit_at_picker=True)
        results.append({"test": "tui_quit_restores_terminal", "status": "passed"})
        if args.artifacts:
            args.artifacts.mkdir(parents=True, exist_ok=True)
            (args.artifacts / "tui-failure.log").write_bytes(failure)
            (args.artifacts / "tui-quit.log").write_bytes(success)
            (args.artifacts / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    for result in results:
        label = "PASS" if result["status"] == "passed" else "SKIP"
        print(f"{label} {result['test']}")


if __name__ == "__main__":
    main()
