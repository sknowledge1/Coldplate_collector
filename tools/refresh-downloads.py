#!/usr/bin/env python3
import argparse
import json
import re
import sys
from pathlib import Path

README = Path(__file__).resolve().parents[1] / "README.md"
RELEASES = "https://github.com/sknowledge1/Coldplate_collector/releases"


def replace_one(text, pattern, link):
    result, count = re.subn(pattern, link, text)
    if count != 1:
        raise ValueError(f"Expected one link for {link}")
    return result


def update_links(text, release):
    tag = release["tag_name"]
    if release["draft"] or release["prerelease"] or not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError("Expected a published stable collector release")
    version = tag[1:]
    programs = {
        "linux": f"Coldplate-Collect-{version}-x86_64.AppImage",
        "windows": f"coldplate-collect-{version}.exe",
    }
    sums = f"Coldplate-Collect-{version}-SHA256SUMS"
    uploaded = {
        asset["name"] for asset in release["assets"]
        if asset["state"] == "uploaded" and asset["size"] > 0
    }
    missing = {*programs.values(), sums, sums + ".minisig"} - uploaded
    if missing:
        raise ValueError(f"Missing release files: {', '.join(sorted(missing))}")

    for platform, name in programs.items():
        text = replace_one(
            text,
            rf'<a href="[^"]+">(?=<img src="docs/download-{platform}\.svg")',
            f'<a href="{RELEASES}/download/{tag}/{name}">',
        )
    return replace_one(
        text,
        rf'<a href="{re.escape(RELEASES)}/tag/[^"]+">[^<]+</a>',
        f'<a href="{RELEASES}/tag/{tag}">{tag}</a>',
    )


def self_test(text):
    files = [
        "Coldplate-Collect-1.2.3-x86_64.AppImage",
        "coldplate-collect-1.2.3.exe",
        "Coldplate-Collect-1.2.3-SHA256SUMS",
        "Coldplate-Collect-1.2.3-SHA256SUMS.minisig",
    ]
    assets = [dict(name=name, state="uploaded", size=1) for name in files]
    release = dict(tag_name="v1.2.3", draft=False, prerelease=False, assets=assets)
    updated = update_links(text, release)
    for name, platform in zip(files, ("linux", "windows")):
        assert f'/download/v1.2.3/{name}"><img src="docs/download-{platform}.svg"' in updated
    assert '/tag/v1.2.3">v1.2.3</a>' in updated
    assert update_links(updated, release) == updated
    for changes in (dict(draft=True), dict(prerelease=True), dict(assets=assets[1:]), dict(assets=assets[:-1])):
        try:
            update_links(text, release | changes)
        except ValueError:
            continue
        raise AssertionError(f"Accepted invalid release: {changes}")


def main():
    parser = argparse.ArgumentParser(description="Update README downloads from GitHub's latest release JSON on stdin.")
    parser.add_argument("--self-test", action="store_true", help="check the buttons with a sample release")
    args = parser.parse_args()
    text = README.read_text(encoding="utf-8")
    if args.self_test:
        self_test(text)
        return
    updated = update_links(text, json.load(sys.stdin))
    if text != updated:
        README.write_text(updated, encoding="utf-8")


if __name__ == "__main__":
    main()
