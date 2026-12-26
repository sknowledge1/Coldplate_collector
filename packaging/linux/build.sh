#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
root="$(pwd -P)"
version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')"
program="dist/Coldplate-Collect-$version-x86_64.AppImage"
mkdir -p dist
image=localhost/coldplate-appimage-build:22.04
podman build --tag "$image" --file packaging/appimage/Containerfile packaging/appimage
mkdir -p target/collect-linux
podman run --rm --userns=keep-id --security-opt label=disable \
    --volume "$root:/src" --workdir /src \
    --env PROGRAM="$program" \
    --env CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" \
    --env CARGO_TARGET_DIR=/src/target/collect-linux \
    --env SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}" \
    "$image" bash -euo pipefail -c '
        export RUSTFLAGS="--remap-path-prefix=/src=/collector --remap-path-prefix=$CARGO_HOME=/cargo --remap-path-prefix=$RUSTUP_HOME=/rustup"
        cargo build --release --locked
        appdir="$(mktemp -d)"
        trap "rm -rf -- \"$appdir\"" EXIT
        install -Dm755 "$CARGO_TARGET_DIR/release/coldplate-collect" "$appdir/usr/bin/coldplate-collect"
        install -Dm644 packaging/linux/coldplate-collect.desktop packaging/coldplate-collect.svg -t "$appdir"
        install -Dm644 LICENSE THIRD-PARTY-NOTICES.txt ui/fonts/LICENSE-NotoSans.txt -t "$appdir/usr/share/licenses/coldplate-collect"
        install -Dm755 packaging/linux/AppRun "$appdir/AppRun"
        for library in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1 libXcursor.so.1 libXrender.so.1 libXfixes.so.3 libXi.so.6 libXext.so.6 libwayland-egl.so.1; do
            source="$(readlink -f "/usr/lib/x86_64-linux-gnu/$library")"
            package="$(dpkg -S "$source" | cut -d: -f1)"
            install -Dm644 "$source" "$appdir/usr/lib/fallback/$library/$library"
            install -Dm644 "/usr/share/doc/$package/copyright" "$appdir/usr/share/licenses/coldplate-collect/$package.copyright"
        done
        ln -s coldplate-collect.svg "$appdir/.DirIcon"
        find "$appdir" -exec touch --no-dereference --date="@$SOURCE_DATE_EPOCH" {} +
        ARCH=x86_64 appimagetool --no-appstream --runtime-file /opt/appimage-runtime-x86_64 \
            --mksquashfs-opt=-no-xattrs "$appdir" "$PROGRAM"
    '
"$program" --appimage-extract-and-run --demo --cli >/dev/null
echo "$program"
