"""Checks a real window: it opens, rests while it is minimized, comes back and closes.

window.py PROGRAM    PROGRAM is the built showcase. Linux needs `xdotool` and a window manager.
"""

import ctypes
import os
import queue
import subprocess
import sys
import threading
import time

TITLE = "Alovira window check"
# Share of one processor that a minimized window may use. It should be close to nothing.
MOST = 0.15
WATCH = 3.0


def processor_time(process):
    """Seconds that the program has kept processors busy."""
    if sys.platform == "win32":
        times = [ctypes.c_ulonglong() for _ in range(4)]
        handle = ctypes.c_void_p(int(process._handle))
        if not ctypes.windll.kernel32.GetProcessTimes(handle, *map(ctypes.byref, times)):
            raise ctypes.WinError()
        return (times[2].value + times[3].value) / 1e7
    if sys.platform == "linux":
        with open(f"/proc/{process.pid}/stat") as f:
            fields = f.read().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")
    shown = subprocess.check_output(["ps", "-o", "cputime=", "-p", str(process.pid)], text=True)
    seconds = 0.0
    for part in shown.strip().replace("-", ":").split(":"):
        seconds = seconds * 60 + float(part)
    return seconds


def restore(process):
    if sys.platform == "win32":
        user = ctypes.windll.user32
        user.FindWindowW.restype = ctypes.c_void_p
        window = user.FindWindowW(None, TITLE)
        if not window:
            raise RuntimeError("there is no window")
        user.ShowWindow(ctypes.c_void_p(window), 9)
        return
    if sys.platform == "linux":
        command = ["xdotool", "search", "--name", TITLE, "windowmap", "windowactivate"]
    else:
        script = (
            'tell application "System Events" to tell (first process whose unix id is '
            f'{process.pid}) to set value of attribute "AXMinimized" of window 1 to false'
        )
        command = ["osascript", "-e", script]
    subprocess.run(command, check=True, timeout=30)


def check(program):
    process = subprocess.Popen([program, "--window"], stdout=subprocess.PIPE, text=True)
    lines = queue.Queue()

    def read():
        for line in process.stdout:
            lines.put(line.strip())
        lines.put(None)

    threading.Thread(target=read, daemon=True).start()

    def expect(start):
        line = lines.get(timeout=60)
        print(line)
        if line is None or not line.startswith(start):
            raise RuntimeError(f"expected {start!r} and got {line!r}")
        return line

    try:
        if expect("minimizes").endswith(" 0 passes"):
            raise RuntimeError("nothing was drawn")
        # The animation of the system has to end first.
        time.sleep(1.5)
        before, begin = processor_time(process), time.monotonic()
        time.sleep(WATCH)
        share = (processor_time(process) - before) / (time.monotonic() - begin)
        print(f"minimized, it uses {share:.1%} of a processor")
        if share > MOST:
            raise RuntimeError("a minimized window has to rest")
        restore(process)
        expect("back")
        expect("closed")
        code = process.wait(timeout=30)
        if code != 0:
            raise RuntimeError(f"it ended with {code}")
    finally:
        process.kill()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        check(sys.argv[1])
    except (RuntimeError, OSError, subprocess.SubprocessError, queue.Empty) as e:
        sys.exit(f"failed: {e!r}")
