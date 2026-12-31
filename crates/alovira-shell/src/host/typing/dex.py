"""Makes `typing.dex` of `Typing.java`, which Alovira loads on Android.

    python crates/alovira-shell/src/host/typing/dex.py

It needs a JDK, and the Android SDK with a platform and the build tools at ANDROID_HOME. Only who changes
`Typing.java` has to run it.
"""

import os
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).parent
# Where the view works at all. `Typing.fits` asks for it.
OLDEST = "29"


def newest(folder: Path) -> Path:
    """The newest version among what is installed there."""
    def version(p: Path) -> list[int]:
        return [int(n) for n in p.name.replace("android-", "").split(".") if n.isdigit()]
    return max(folder.iterdir(), key=version)


def main() -> None:
    sdk = Path(os.environ["ANDROID_HOME"])
    system = newest(sdk / "platforms") / "android.jar"
    d8 = newest(sdk / "build-tools") / "lib" / "d8.jar"
    with tempfile.TemporaryDirectory() as out:
        java = ["javac", "--release", "11", "-encoding", "UTF-8", "-Xlint:-options"]
        subprocess.run([*java, "-cp", system, "-d", out, HERE / "Typing.java"], check=True)
        classes = sorted(Path(out).rglob("*.class"))
        tool = ["java", "-cp", d8, "com.android.tools.r8.D8", "--release", "--min-api", OLDEST]
        subprocess.run([*tool, "--lib", system, "--output", out, *classes], check=True)
        (HERE / "typing.dex").write_bytes((Path(out) / "classes.dex").read_bytes())


if __name__ == "__main__":
    main()
