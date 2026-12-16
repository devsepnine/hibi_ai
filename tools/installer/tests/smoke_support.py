import errno
import fcntl
import os
import pty
import re
import select
import signal
import struct
import subprocess
import sys
import termios
import time


class ScreenText(bytes):
    pass


def screen_text(output):
    rows = {}
    row = column = 1
    pattern = r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\].*?(?:\x07|\x1b\\)|[^\x1b]+"
    for token in re.findall(pattern, output.decode(errors="replace"), re.S):
        if token.startswith("\x1b["):
            values = token[2:-1]
            if token[-1] in "Hf":
                numbers = [int(value) if value else 1 for value in values.split(";")]
                row, column = (numbers + [1])[:2]
            elif token[-1] == "J" and values in ("2", "3"):
                rows.clear()
            elif token[-1] == "K":
                current = rows.setdefault(row, {})
                for key in list(current):
                    if values == "2" or (key <= column if values == "1" else key >= column):
                        del current[key]
            continue
        if token.startswith("\x1b"):
            continue
        for char in token:
            if char == "\r":
                column = 1
            elif char == "\n":
                row += 1
            elif char >= " ":
                rows.setdefault(row, {})[column] = char
                column += 1
    return "\n".join(
        "".join(cells.get(column, " ") for column in range(1, max(cells, default=0) + 1))
        for _, cells in sorted(rows.items())
    ).encode()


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
    return result.stdout


def terminal(binary, cwd, env, quit_at_picker=False, steps=(), size=(40, 120)):
    master, slave = pty.openpty()
    before = termios.tcgetattr(slave)
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", *size, 0, 0))
    process = None

    def establish_terminal():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    try:
        command = [str(binary)]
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
        result, step, sent_quit = terminal_interaction(master, process, steps, quit_at_picker)
        if os.uname().sysname == "Darwin":
            assert process.returncode != 90, result.decode(errors="replace")[-1800:]
        else:
            assert termios.tcgetattr(slave) == before, "Terminal input flags were not restored"
        assert b"\x1b[?1049h" in result, "Terminal never entered alternate screen"
        assert b"\x1b[?1049l" in result, "Terminal never left alternate screen"
        assert b"\x1b[?25h" in result, "Cursor visibility was not restored"
        if quit_at_picker:
            assert step == len(steps), "Terminal did not render the expected update state"
            assert steps or sent_quit, "CLI picker was never rendered"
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


def terminal_interaction(master, process, steps, quit_at_picker):
    output = bytearray()
    sent_quit = False
    step = 0
    since = 0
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
            if step < len(steps):
                marker, keys = steps[step]
                observed = screen_text(output) if isinstance(marker, ScreenText) else output[since:]
                if marker in observed:
                    step += 1
                    since = len(output)
                    os.write(master, keys() if callable(keys) else keys)
            elif not steps and quit_at_picker and not sent_quit and b"Select target" in output:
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
        expected = f" waiting for {steps[step][0]!r}" if step < len(steps) else ""
        raise AssertionError(f"Terminal command did not exit within 15 seconds{expected}: "
                             + screen_text(output).decode(errors="replace")[-2400:])

    return bytes(output), step, sent_quit


def git_sync_output(binary, cwd, env, row):
    return terminal(binary, cwd, env, quit_at_picker=True, size=(40, 360), steps=(
        (b"Select target", b"R" + b"j" * row + b"f"),
        (b"[i]Result details", b"qq"),
    ))


def sync_git(binary, cwd, env, row=1, *, success=True):
    output = git_sync_output(binary, cwd, env, row)
    assert (b": updated" in output) == success, output[-2500:]
    return output


def git_sync_command(binary, row=1):
    return [sys.executable, os.path.abspath(__file__), str(binary), str(row)]


if __name__ == "__main__":
    output = git_sync_output(sys.argv[1], os.getcwd(), os.environ, int(sys.argv[2]))
    if b": updated" not in output:
        sys.stderr.buffer.write(output[-3000:])
        sys.exit(1)
