#!/usr/bin/env bash
# Run from any directory. Development builds get disposable app trees and locks.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
mode=${1:-locked}
if [[ "$mode" == --day-src && $# == 2 ]]; then
    framework=$(cd "$2" && pwd)
    scratch=$(mktemp -d "${TMPDIR:-/tmp}/day-ports.XXXXXXXX")
    echo "Development builds and patched locks are in $scratch"
    (cd "$framework" && cargo build --locked -p day-cli --bin day --target-dir "$framework/target")
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    cli="$framework/target/debug/day"
elif [[ "$mode" != locked || $# -gt 1 ]]; then
    echo "Usage: $0 [--day-src PATH]" >&2
    exit 2
fi
for project in Reply Jetnews Scrumdinger Landmarks MaterialCatalog; do
    echo "Checking $project"
    app="$repo/$project/Day"
    if [[ "$mode" == --day-src ]]; then
        dest="$scratch/$project"
        mkdir -p "$dest/Day"
        rsync -a --exclude=.cargo --exclude=target --exclude=build --exclude=.git \
            --exclude='*.local.xcconfig' "$app/" "$dest/Day/"
        app="$dest/Day"
    fi
    (
        cd "$app"
        cargo fmt --all -- --check
        if [[ "$mode" == --day-src ]]; then
            "$cli" patch --local "$framework"
            "$cli" patch --check
        fi
        cargo metadata --format-version 1 --locked --filter-platform aarch64-apple-ios-sim >/dev/null
        cargo test --locked --lib
        cargo clippy --locked --all-targets -- -D warnings
    )
done
