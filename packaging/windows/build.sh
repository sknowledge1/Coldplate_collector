#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')"
program="dist/coldplate-collect-$version.exe"
target=x86_64-pc-windows-gnu
export_dir=target/collect-windows
flags=(
    "--remap-path-prefix=$HOME=/build"
    "--remap-path-prefix=$(realpath "$HOME")=/build"
    "--remap-path-prefix=$PWD=/collector"
    "--remap-path-prefix=$(pwd -P)=/collector"
)
encoded=$(IFS=$'\x1f'; printf '%s' "${flags[*]}")
tools/dev env CARGO_ENCODED_RUSTFLAGS="$encoded" cargo build --locked --release \
    --target "$target" --target-dir "$export_dir"
mkdir -p dist
tools/dev x86_64-w64-mingw32-strip --strip-all -o "$program" \
    "$export_dir/$target/release/coldplate-collect.exe"
install -Dm644 LICENSE THIRD-PARTY-NOTICES.txt ui/fonts/LICENSE-NotoSans.txt -t dist/coldplate-collect-licenses
echo "$program"
