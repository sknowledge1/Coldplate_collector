#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COLDPLATE = "https://github.com/sknowledge1/Coldplate"
CRATES = {"coldplate-i18n", "coldplate-proto", "coldplate-device", "coldplate-ipc"}
WINDOW = "crates/coldplate-ui/ui"
COPIES = {
    "LICENSE": "LICENSE",
    "rust-toolchain.toml": "rust-toolchain.toml",
    "ui/theme.slint": f"{WINDOW}/theme.slint",
    "ui/fonts/LICENSE-NotoSans.txt": f"{WINDOW}/fonts/LICENSE-NotoSans.txt",
    "ui/fonts/NotoSans-Bold.ttf": f"{WINDOW}/fonts/NotoSans-Bold.ttf",
    "ui/fonts/NotoSans-Light.ttf": f"{WINDOW}/fonts/NotoSans-Light.ttf",
    "ui/fonts/NotoSans-Regular.ttf": f"{WINDOW}/fonts/NotoSans-Regular.ttf",
    "ui/fonts/NotoSans-SemiBold.ttf": f"{WINDOW}/fonts/NotoSans-SemiBold.ttf",
    "packaging/coldplate-collect.svg":
        "assets/icons/flow-window/copper/hicolor/scalable/apps/io.github.sknowledge1.Coldplate.svg",
    "packaging/release-key.pub": "packaging/release-key.pub",
    "packaging/appimage/Containerfile": "packaging/appimage/Containerfile",
}


class Problem(Exception):
    pass


def git(*arguments, folder=ROOT):
    done = subprocess.run(["git", *arguments], cwd=folder, capture_output=True)
    if done.returncode:
        raise Problem(f"git {arguments[0]}: {done.stderr.decode('utf-8', 'replace').strip()}")
    return done.stdout


def pinned():
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))
    tables = [manifest, *manifest.get("target", {}).values()]
    found = {}
    for table in tables:
        for name, wanted in table.get("dependencies", {}).items():
            if name.startswith("coldplate-"):
                if not isinstance(wanted, dict) or wanted.get("git") != COLDPLATE:
                    raise Problem(f"Cargo.toml: {name} does not come from {COLDPLATE}")
                found[name] = wanted.get("rev", "")
    if set(found) != CRATES:
        raise Problem(f"Cargo.toml: expected {', '.join(sorted(CRATES))}, found {', '.join(sorted(found))}")
    revisions = set(found.values())
    if len(revisions) != 1 or not re.fullmatch(r"[0-9a-f]{40}", *revisions):
        raise Problem("Cargo.toml: every Coldplate crate needs the same full commit as its rev")
    revision = revisions.pop()
    locked = tomllib.loads((ROOT / "Cargo.lock").read_text("utf-8"))["package"]
    source = f"git+{COLDPLATE}?rev={revision}#{revision}"
    for package in locked:
        if package["name"] in CRATES and package.get("source") != source:
            raise Problem(f"Cargo.lock: {package['name']} is not at {revision}")
    return revision


def fetched(revision):
    folder = ROOT / "target/coldplate.git"
    if not folder.is_dir():
        folder.parent.mkdir(exist_ok=True)
        git("init", "--quiet", "--bare", str(folder))
        git("remote", "add", "origin", COLDPLATE, folder=folder)
    known = subprocess.run(["git", "cat-file", "-e", f"{revision}:LICENSE"], cwd=folder, capture_output=True)
    if known.returncode:
        git("fetch", "--quiet", "--depth=1", "origin", revision, folder=folder)
    return folder


def main():
    parser = argparse.ArgumentParser(
        description="Compares the files copied from Coldplate with the commit Cargo.toml pins.",
        epilog="Downloads that commit once into target/. Exits with 1 if a copy differs.",
    )
    parser.add_argument("--write", action="store_true", help="copy the files again, after the pin moved")
    write = parser.parse_args().write
    try:
        revision = pinned()
        folder = fetched(revision)
        differ = []
        for copy, original in COPIES.items():
            wanted = git("cat-file", "blob", f"{revision}:{original}", folder=folder)
            path = ROOT / copy
            if not path.is_file() or path.read_bytes() != wanted:
                differ.append(copy)
                if write:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(wanted)
    except Problem as problem:
        print(f"copies: {problem}", file=sys.stderr)
        return 2
    for copy in differ:
        print(f"{'wrote' if write else 'differs from Coldplate'}: {copy}")
    if differ and not write:
        print("run tools/copies.py --write, or move the change to Coldplate", file=sys.stderr)
        return 1
    print(f"{len(COPIES)} copies equal Coldplate {revision}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
