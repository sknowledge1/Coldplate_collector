#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

usage() {
    cat <<'EOF'
usage: tools/sign-release.sh

Writes dist/Coldplate-Collect-<version>-SHA256SUMS for both programs in dist/
and signs it into a .minisig file beside it. Then it checks the signature with
packaging/release-key.pub. Run it on the host, or as
tools/dev tools/sign-release.sh.

The key is Coldplate's release key: $COLDPLATE_SIGNING_KEY, or else
internal_use/release/minisign.key in the Coldplate checkout beside this one,
or in the one COLDPLATE_CHECKOUT names. The trusted comment is
"Coldplate Collector <version>", with the version from Cargo.toml. Coldplate
accepts nothing else for that release.
EOF
}

case "${1:-}" in
    "") ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
esac

cd "$root"

key="${COLDPLATE_SIGNING_KEY:-}"
if [ -z "$key" ]; then
    key="${COLDPLATE_CHECKOUT:-$root/../Coldplate}/internal_use/release/minisign.key"
fi
version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')"
comment="Coldplate Collector $version"
files=("Coldplate-Collect-$version-x86_64.AppImage" "coldplate-collect-$version.exe")
sums="Coldplate-Collect-$version-SHA256SUMS"

if command -v minisign >/dev/null; then
    minisign=(minisign)
else
    minisign=("$root/tools/dev" minisign)
fi

if [ ! -f "$key" ]; then
    echo "no signing key at $key; set COLDPLATE_SIGNING_KEY" >&2
    exit 1
fi
for file in "${files[@]}"; do
    if [ ! -f "dist/$file" ]; then
        echo "dist/$file is missing: build both programs first" >&2
        exit 1
    fi
done

(cd dist && sha256sum "${files[@]}" > "$sums")
rm -f "dist/$sums.minisig"
"${minisign[@]}" -S -s "$key" -m "dist/$sums" -t "$comment"

signed="$("${minisign[@]}" -V -Q -p packaging/release-key.pub -m "dist/$sums")"
if [ "$signed" != "$comment" ]; then
    echo "the signature says \"$signed\", not \"$comment\"" >&2
    exit 1
fi
cat "dist/$sums"
echo "Signed for $comment. Upload dist/$sums and dist/$sums.minisig with both programs."
