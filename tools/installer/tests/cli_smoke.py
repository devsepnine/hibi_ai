#!/usr/bin/env python3
"""Check headless CLI flags and terminal cleanup using isolated Unix PTYs.

Uses Python's standard library only. Every invocation gets a temporary HOME.
Example: python tools/installer/tests/cli_smoke.py --binary tools/installer/target/release/hibi
"""

import argparse
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import select
import shutil
import signal
import struct
import sys
import subprocess
import tempfile
import termios
import time


def isolated_environment(home):
    env = os.environ.copy()
    for name in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XAUTHORITY", "XDG_RUNTIME_DIR"):
        env.pop(name, None)
    env.update(
        HOME=str(home),
        USERPROFILE=str(home),
        XDG_CONFIG_HOME=str(home / ".config"),
        XDG_CACHE_HOME=str(home / ".cache"),
        XDG_DATA_HOME=str(home / ".local/share"),
        TERM="xterm-256color",
        NO_COLOR="1",
    )
    return env


def cli(binary, arguments, cwd, env):
    result = subprocess.run(
        [str(binary), *arguments], cwd=cwd, env=env,
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        timeout=15, check=False,
    )
    assert result.returncode == 0, result.stdout.decode(errors="replace")
    assert b"\x1b[?1049h" not in result.stdout, "Headless command entered alternate screen"
    assert b"GUI startup failed" not in result.stdout, result.stdout.decode(errors="replace")
    return result.stdout


def git_source_sync(binary, root):
    home = root / "git-home"
    sources = home / ".hibi/sources.yaml"
    sources.parent.mkdir(parents=True)
    remote = root / "git-remote"
    remote.mkdir()
    config = home / "gitconfig"
    clean = {k: v for k, v in isolated_environment(home).items() if not k.startswith("GIT_")}
    env = dict(clean, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=str(config),
               GIT_ALLOW_PROTOCOL="file", GIT_AUTHOR_NAME="Hibi test", GIT_AUTHOR_EMAIL="test@example.invalid",
               GIT_COMMITTER_NAME="Hibi test", GIT_COMMITTER_EMAIL="test@example.invalid")

    def git(*arguments, data=None):
        return subprocess.check_output(["git", *arguments], cwd=remote, env=env, input=data, timeout=15).strip()

    git("init", "-q", "-b", "first")
    for branch in ("first", "second"):
        blob = git("hash-object", "-w", "--stdin", data=f"{branch}\n".encode())
        tree = git("mktree", data=b"100644 blob " + blob + b"\tAGENTS.md\n")
        revision = git("commit-tree", os.fsdecode(tree), "-m", branch)
        git("update-ref", f"refs/heads/{branch}", os.fsdecode(revision))
    url = "https://example.invalid/hibi-fixture.git"
    git("config", "--file", str(config), "clone.defaultRemoteName", "upstream")
    launcher = root / "launcher"
    git("init", "-q", "-b", "main", launcher)
    (launcher / "agents").mkdir()
    (launcher / "settings.json").write_text("{}")
    marker = launcher / "AGENTS.md"
    marker.write_text("committed")
    git("-C", launcher, "add", marker)
    git("-C", launcher, "commit", "-qm", "launcher")
    marker.write_text("staged")
    git("-C", launcher, "add", marker)
    marker.write_text("unstaged")
    git("-C", launcher, "remote", "add", "origin", url)
    git_dir = launcher / ".git"
    sync_env = dict(env, GIT_DIR=str(git_dir), GIT_COMMON_DIR=str(git_dir), GIT_WORK_TREE=str(launcher),
                    GIT_INDEX_FILE=str(git_dir / "index"), GIT_OBJECT_DIRECTORY=str(git_dir / "objects"),
                    GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0=f"url.{remote.as_uri()}.insteadOf",
                    GIT_CONFIG_VALUE_0=url)

    def launcher_files():
        return {p.relative_to(launcher): p.read_bytes() for p in launcher.rglob("*") if p.is_file()}

    original = launcher_files()
    git("tag", "first", "refs/heads/second")
    git("tag", "lightweight", "refs/heads/first")
    git("tag", "-a", "annotated", "-m", "fixture", "refs/heads/second")
    sources.write_text(f"auto_update: false\nsources:\n  - type: git\n    url: {url}\n"
                       + "".join(f"  - type: git\n    url: {url}\n    branch: {ref}\n"
                                 for ref in ("first", "lightweight", "annotated")))
    cli(binary, ["--sync"], launcher, sync_env)
    assert launcher_files() == original, "Cloning changed the launching repository"
    cache = home / ".hibi/cache/git"

    def checkout(ref):
        key = hashlib.sha256(json.dumps([url, ref], separators=(",", ":")).encode()).hexdigest()
        return cache / key

    def cached(ref):
        return (checkout(ref) / "AGENTS.md").read_text().strip()

    assert [cached(ref) for ref in (None, "first", "lightweight", "annotated")] == [
        "first", "first", "first", "second"]
    default = checkout(None)
    timestamp = default / ".hibi_last_fetch"
    assert timestamp.read_text().isdigit()
    timestamp.unlink()
    timestamp.symlink_to("AGENTS.md")
    include = default / ".git" / "remote.inc"
    for field in ("url", "fetch"):
        key = f"remote.upstream.{field}"
        value = os.fsdecode(git("-C", default, "config", "--get", key))
        git("config", "--file", include, key, value)
    git("-C", default, "config", "--remove-section", "remote.upstream")
    git("-C", default, "config", "include.path", include.name)
    git("-C", default, "remote", "add", "origin", (root / "unrelated-remote").as_uri())
    git("-C", default, "remote", "set-url", "--add", "origin", url)
    git("symbolic-ref", "HEAD", "refs/heads/second")
    git("tag", "-f", "lightweight", "refs/heads/second")
    git("tag", "-fa", "annotated", "-m", "updated", "refs/heads/first")
    cli(binary, ["--sync"], launcher, sync_env)
    assert launcher_files() == original, "Refreshing a cache changed the launching repository"
    assert [cached(ref) for ref in (None, "first", "lightweight", "annotated")] == [
        "second", "first", "second", "first"]
    assert not timestamp.is_symlink() and timestamp.read_text().isdigit()

    legacy = cache.parent / "example.invalid_hibi-fixture"
    checkout("first").rename(legacy)
    remote.rename(root / "unavailable")
    sources.write_text(f"sources:\n  - type: git\n    url: {url}\n    branch: first\n")
    offline = subprocess.run([binary, "--sync"], cwd=launcher, env=sync_env, capture_output=True, timeout=15)
    assert offline.returncode != 0 and b"stale" in offline.stdout, offline.stdout + offline.stderr
    assert (legacy / "AGENTS.md").read_text().strip() == "first"
    assert launcher_files() == original, "Falling back to a legacy cache changed the launching repository"


def terminal(binary, cwd, env, quit_at_picker=False):
    master, slave = pty.openpty()
    before = termios.tcgetattr(slave)
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
    process = None
    output = bytearray()
    sent_quit = False

    def establish_terminal():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    try:
        command = [str(binary), "--tui"]
        if os.uname().sysname == "Darwin":
            # Darwin revokes the slave PTY when its session leader exits.
            # Keep the session alive until the child's terminal flags are checked.
            command = [sys.executable, "-c", """
import subprocess, sys, termios
before = termios.tcgetattr(0)
result = subprocess.run(sys.argv[1:]).returncode
after = termios.tcgetattr(0)
# PENDIN is the Darwin kernel's pending input state after cooked mode resumes.
before[3] &= ~termios.PENDIN
after[3] &= ~termios.PENDIN
sys.exit(result if before == after else 90)
""", *command]
        process = subprocess.Popen(
            command, cwd=cwd, env=env,
            stdin=slave, stdout=slave, stderr=slave,
            close_fds=True, preexec_fn=establish_terminal,
        )
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            readable, _, _ = select.select([master], [], [], .1)
            if readable:
                try:
                    chunk = os.read(master, 65536)
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
                    chunk = b""
                output.extend(chunk)
                if b"\x1b]11;?" in chunk:
                    os.write(master, b"\x1b]11;rgb:1e1e/1e1e/2e2e\x1b\\")
                if quit_at_picker and not sent_quit and b"Select target" in output:
                    os.write(master, b"q")
                    sent_quit = True
            if process.poll() is not None:
                # Read all final escape sequences written immediately before exit.
                while select.select([master], [], [], 0)[0]:
                    try:
                        chunk = os.read(master, 65536)
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                        break
                    if not chunk:
                        break
                    output.extend(chunk)
                break
        else:
            raise AssertionError("Terminal command did not exit within 15 seconds: "
                                 + output.decode(errors="replace")[-1200:])

        result = bytes(output)
        if os.uname().sysname == "Darwin":
            assert process.returncode != 90, result.decode(errors="replace")[-1800:]
        else:
            assert termios.tcgetattr(slave) == before, "Terminal input flags were not restored"
        assert b"\x1b[?1049h" in result, "Terminal never entered alternate screen"
        assert b"\x1b[?1049l" in result, "Terminal never left alternate screen"
        assert b"\x1b[?25h" in result, "Cursor visibility was not restored"
        if quit_at_picker:
            assert sent_quit, "CLI picker was never rendered"
            assert process.returncode == 0, result.decode(errors="replace")[-1200:]
        else:
            assert process.returncode != 0, "Initialization failure returned exit status zero"
            assert b"Cannot find source directory" in result, result.decode(errors="replace")[-1200:]
        return result
    finally:
        if process is not None and process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=5)
        if os.uname().sysname != "Darwin":
            termios.tcsetattr(slave, termios.TCSANOW, before)
        os.close(master)
        os.close(slave)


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
        home = root / "home"
        home.mkdir()
        isolated = root / "isolated"
        isolated.mkdir()
        copied = isolated / "hibi"
        shutil.copy2(binary, copied)
        env = isolated_environment(home)
        gui_enabled = False
        for name, arguments, expected in (
            ("help_without_display", ["--help"], b"Usage: hibi"),
            ("version_without_display", ["--version"], b"hibi "),
            ("help_precedes_sync_and_terminal", ["--sync", "--tui", "--help"], b"Usage: hibi"),
            ("version_precedes_sync", ["--sync", "--version"], b"hibi "),
        ):
            output = cli(copied, arguments, isolated, env)
            assert expected in output, output.decode(errors="replace")
            if arguments == ["--help"]:
                gui_enabled = b"launch the desktop installer" in output
            if "precedes" in name:
                assert b"Syncing sources" not in output
            results.append({"test": name, "status": "passed"})
        if gui_enabled:
            licenses = cli(copied, ["--font-licenses"], isolated, env)
            expected = repository / "tools/installer/assets/fonts/FONT-LICENSES.txt"
            assert licenses.splitlines() == expected.read_bytes().splitlines()
            results.append({"test": "bundled_font_notices_without_display", "status": "passed"})
        if gui_enabled and os.uname().sysname == "Linux":
            result = subprocess.run(
                [str(copied)], cwd=isolated, env=env, stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=15, check=False,
            )
            assert result.returncode != 0, "Headless GUI startup unexpectedly succeeded"
            assert b"--tui" in result.stdout, result.stdout.decode(errors="replace")
            assert b"panicked" not in result.stdout.lower(), result.stdout.decode(errors="replace")
            results.append({"test": "headless_gui_reports_terminal_guidance_without_panic", "status": "passed"})
        else:
            results.append({"test": "headless_gui_reports_terminal_guidance_without_panic", "status": "skipped"})
        output = cli(copied, ["--sync"], repository, env)
        assert b"bundled: local" in output, output.decode(errors="replace")
        results.append({"test": "sync_with_isolated_home", "status": "passed"})
        sources = home / ".hibi/sources.yaml"
        sources.parent.mkdir(exist_ok=True)
        sources.write_text(f'sources:\n  - type: local\n    path: "{root / "missing-source"}"\n')
        failed_sync = subprocess.run(
            [str(copied), "--sync"], cwd=repository, env=env, stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=15, check=False,
        )
        assert failed_sync.returncode != 0, failed_sync.stdout.decode(errors="replace")
        assert b"Failed to resolve source" in failed_sync.stdout, failed_sync.stdout.decode(errors="replace")
        sources.unlink()
        results.append({"test": "sync_reports_a_failed_source", "status": "passed"})
        git_source_sync(copied, root)
        results.append({"test": "manual_sync_refreshes_distinct_git_refs_in_isolated_checkouts", "status": "passed"})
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
