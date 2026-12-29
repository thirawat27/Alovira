"""Checks a real window: it opens, opens a second one, rests while it is minimized, comes back and closes.
On Linux it also opens maximized and where it was the last time, and is hidden and shown again.
On macOS its menus are used, and it is quit from one and with Cmd+Q. It refuses the first time.

window.py PROGRAM [--lose-card] [--stay]
window.py PROGRAM --scale

PROGRAM is the built showcase. Linux needs `xdotool` and a window manager.
--lose-card  The graphics card is lost some times. PROGRAM has to be built for that, with
             RUSTFLAGS="--cfg alovira_lose_card".
--stay       The window is not minimized. Nobody can bring one back under Wayland.
--scale      Changes the scale of X11 while a window is open, which has to keep its size in points.
             Needs `xsettingsd`, and a screen without the settings of a desktop.
"""

import ctypes
import os
import queue
import signal
import subprocess
import sys
import tempfile
import threading
import time

TITLE = "Alovira window check"
# Share of one processor that a minimized window may use. It should be close to nothing.
MOST = 0.15
WATCH = 3.0
LOSSES = 5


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


def repeat_keys(on):
    """Whether X11 repeats a key that is held down."""
    x11 = ctypes.CDLL("libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    display = ctypes.c_void_p(x11.XOpenDisplay(None))
    (x11.XAutoRepeatOn if on else x11.XAutoRepeatOff)(display)
    x11.XCloseDisplay(display)


def wait_for_manager():
    """Waits for the window manager of X11, which may take longer to start than the program. What a
    window asks of it before that is lost."""
    x11 = ctypes.CDLL("libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XDefaultRootWindow.restype = ctypes.c_ulong
    x11.XListProperties.restype = ctypes.POINTER(ctypes.c_ulong)
    display = ctypes.c_void_p(x11.XOpenDisplay(None))
    if not display:
        raise RuntimeError("there is no screen")
    root = ctypes.c_ulong(x11.XDefaultRootWindow(display))
    # It says on the root window what it can do.
    x11.XInternAtom.restype = ctypes.c_ulong
    says = x11.XInternAtom(display, b"_NET_SUPPORTED", False)
    end = time.monotonic() + 30
    while True:
        count = ctypes.c_int()
        properties = x11.XListProperties(display, root, ctypes.byref(count))
        found = says in properties[: count.value]
        if properties:
            x11.XFree(properties)
        if found:
            break
        if time.monotonic() > end:
            raise RuntimeError("there is no window manager")
        time.sleep(0.05)
    x11.XCloseDisplay(display)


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
        # A key that is down before the window has the focus must do nothing in it. When it repeats
        # it is pressed anew, which counts.
        command = ["xdotool", "keydown", "BackSpace", "search", "--name", TITLE]
        command += ["windowmap", "windowactivate", "--sync", "sleep", "0.3"]
        repeat_keys(False)
        try:
            subprocess.run(command, check=True, timeout=30)
        finally:
            subprocess.run(["xdotool", "keyup", "BackSpace"], timeout=30)
            repeat_keys(True)
        return
    else:
        script = (
            'tell application "System Events" to tell (first process whose unix id is '
            f'{process.pid}) to set value of attribute "AXMinimized" of window 1 to false'
        )
        command = ["osascript", "-e", script]
    subprocess.run(command, check=True, timeout=30)


def do_on_mac(process, how):
    script = f"""
        tell application "System Events"
            set checked to first process whose unix id is {process.pid}
            set frontmost of checked to true
            delay 1
            if not frontmost of checked then error "the window is not in front"
            {how}
        end tell"""
    subprocess.run(["osascript", "-e", script], check=True, timeout=30)


def read_lines(process):
    """Lines that the program writes, and `None` when it has ended."""
    lines = queue.Queue()

    def read():
        for line in process.stdout:
            lines.put(line.strip())
        lines.put(None)

    threading.Thread(target=read, daemon=True).start()
    return lines


def expect_line(lines, start):
    line = lines.get(timeout=60)
    print(line)
    if line is None or not line.startswith(start):
        raise RuntimeError(f"expected {start!r} and got {line!r}")
    return line


def check_scale(program):
    """winit goes on with the old scale until the window moves, and then lets it grow again."""
    wait_for_manager()
    scales = [1, 1.5, 2, 1]
    with tempfile.NamedTemporaryFile("w", suffix=".conf") as file:

        def write(scale):
            file.seek(0)
            file.truncate()
            file.write(f"Xft/DPI {int(96 * 1024 * scale)}\n")
            file.flush()

        write(scales[0])
        settings = subprocess.Popen(["xsettingsd", "-c", file.name])
        process = None
        try:
            time.sleep(1)
            if settings.poll() is not None:
                raise RuntimeError("the screen has settings of its own")
            command = [program, "--scales", str(len(scales))]
            process = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
            lines = read_lines(process)
            for i, scale in enumerate(scales):
                if i > 0:
                    write(scale)
                    settings.send_signal(signal.SIGHUP)
                expect_line(lines, f"400 x 300 at {scale}")
                if i + 1 < len(scales):
                    move = ["windowmove", str(100 + 20 * i), "100"]
                    command = ["xdotool", "search", "--name", TITLE, *move]
                    subprocess.run(command, check=True, timeout=30)
                    # When it changes now, that is the next line.
                    time.sleep(1.5)
            expect_line(lines, "closed")
            code = process.wait(timeout=30)
            if code != 0:
                raise RuntimeError(f"it ended with {code}")
        finally:
            settings.kill()
            if process:
                process.kill()


def check(program, losses, stay):
    if sys.platform == "linux" and not stay:
        wait_for_manager()
    command = [program, "--window", str(losses), "stay" if stay else "minimize"]
    process = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
    lines = read_lines(process)

    def expect(start):
        return expect_line(lines, start)

    def expect_drawn(start):
        if expect(start).endswith(" 0 passes"):
            raise RuntimeError("nothing was drawn")

    def rest_and_return():
        expect_drawn("minimizes")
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

    try:
        for _ in range(losses):
            expect("card is back")
        expect_drawn("the second window closes")
        if not stay:
            rest_and_return()
        if sys.platform == "darwin":
            expect_drawn("waits to be quit")
            item = 'menu item "Ping & Pong" of menu 1 of menu bar item "Check"'
            do_on_mac(process, f"click {item} of menu bar 1 of checked")
            expect("an item of the menu")
            do_on_mac(process, 'keystroke "p" using command down')
            expect("an item of the menu")
            # The first menu belongs to the system.
            menu = "menu 1 of menu bar item 2 of menu bar 1 of checked"
            do_on_mac(process, f"click last menu item of {menu}")
            expect("refuses to quit")
            do_on_mac(process, 'keystroke "q" using command down')
            expect("quits")
        else:
            expect_drawn("closes")
        expect("closed")
        code = process.wait(timeout=30)
        if code != 0:
            raise RuntimeError(f"it ended with {code}")
    finally:
        process.kill()


if __name__ == "__main__":
    program, *flags = sys.argv[1:] or [""]
    if not program or not ({"--lose-card", "--stay"}.issuperset(flags) or flags == ["--scale"]):
        sys.exit(__doc__)
    try:
        if "--scale" in flags:
            check_scale(program)
        else:
            check(program, LOSSES if "--lose-card" in flags else 0, "--stay" in flags)
    except (RuntimeError, OSError, subprocess.SubprocessError, queue.Empty) as e:
        sys.exit(f"failed: {e!r}")
