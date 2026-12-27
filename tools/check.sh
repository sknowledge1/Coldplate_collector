#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit

usage() {
    cat <<'USAGE'
usage: tools/check.sh [--fast]

Runs every check of this repository and lists the failed ones at the end.
--fast leaves out the compiler, the tests and the licences.
USAGE
}

fast=0
case "${1:-}" in
    "") ;;
    --fast) fast=1 ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
esac

failed=()
check() {
    printf '\n$ %s\n' "$*"
    "$@" || failed+=("$*")
}

check python3 -B tools/copies.py
check python3 -B tools/extract-texts.py --self-test
check python3 -B tools/extract-texts.py --check --sync --lint --complete all
check python3 -B tools/lint-comments.py --self-test
check python3 -B tools/lint-comments.py
check python3 -B tools/lint-size.py --self-test
check python3 -B tools/lint-size.py
check python3 -B tools/lint-docs.py
check python3 -B tools/refresh-downloads.py --self-test
check python3 -B tools/lint-changelog.py
check tools/dev cargo fmt --check
check tools/dev shellcheck tools/dev tools/*.sh packaging/*/build.sh
if [ "$fast" = 0 ]; then
    check tools/dev cargo clippy --locked --all-targets -- -D warnings
    check tools/dev cargo clippy --locked --target x86_64-pc-windows-gnu -- -D warnings
    check tools/dev cargo test --locked --no-fail-fast
    check tools/dev cargo deny check advisories bans licenses sources
fi

echo
if [ "${#failed[@]}" -gt 0 ]; then
    printf 'failed: %s\n' "${failed[@]}" >&2
    exit 1
fi
echo "every check passed"
