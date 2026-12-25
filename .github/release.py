"""Publishes the crates of this workspace.

release.py check VERSION            fails unless all crates have this version
release.py publish VERSION [FLAGS]  publishes the crates that are not on crates.io yet
"""

import json
import subprocess
import sys
import urllib.error
import urllib.request


def crates():
    command = ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"]
    packages = json.loads(subprocess.check_output(command))["packages"]
    # `publish = false` is an empty list here.
    return {p["name"]: p["version"] for p in packages if p["publish"] is None}


def is_published(name, version):
    url = f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}"
    request = urllib.request.Request(url, headers={"User-Agent": "release-script"})
    try:
        with urllib.request.urlopen(request, timeout=30) as answer:
            return any(json.loads(line)["vers"] == version for line in answer)
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return False
        raise


def check(version):
    if version == "1.0.0":
        with open("docs/1.0.md", encoding="utf-8") as f:
            lines = f.read().splitlines()
        left = [line for line in lines if line.startswith("- [ ]")]
        if left or not any(line.startswith("- [x]") for line in lines):
            sys.exit("\n".join(["docs/1.0.md is not done:", *left]))
    for name, found in crates().items():
        if found != version:
            sys.exit(f"{name} has version {found}, but the tag says {version}")
    with open("CHANGELOG.md", encoding="utf-8") as f:
        if f"## {version}" not in f.read().splitlines():
            sys.exit(f"CHANGELOG.md says nothing about {version}")
    print(f"everything has version {version}")


def publish(version, flags):
    # A release that stopped halfway goes on with the rest when it runs again.
    names = crates()
    done = [name for name in names if is_published(name, version)]
    for name in done:
        print(f"{name} {version} is already published")
    if len(done) == len(names):
        return
    skip = [part for name in done for part in ("--exclude", name)]
    command = ["cargo", "publish", "--workspace", "--locked", *skip, *flags]
    print(" ".join(command), flush=True)
    sys.exit(subprocess.call(command))


match sys.argv[1:]:
    case ["check", version]:
        check(version)
    case ["publish", version, *flags]:
        publish(version, flags)
    case _:
        sys.exit(__doc__)
