#!/usr/bin/env bash
# Builds CLIQ's macOS files on Linux, so that publishing never waits for one of GitHub's Mac
# machines: a job that finds none is cancelled after 15 minutes. CLIQ needs nothing from Apple but
# the system library, whose symbol list comes with the zig linker. A real Mac tests the results in
# .github/workflows/python.yml ("test (macos-latest ...)").
#
#   scripts/build_mac.sh wheel   aarch64|x86_64 OUT_DIR    the Python package, one .whl
#   scripts/build_mac.sh program aarch64|x86_64 OUT_DIR    the command line program, `cliq`
#
# Needs Rust with rustup, and the tools of .github/mac-build/requirements.txt on the PATH.
set -euo pipefail

usage() { sed -n '7,8s/^# *//p' "$0" >&2; exit 2; }
[[ $# -eq 3 ]] || usage
kind=$1 arch=$2
case "$kind/$arch" in wheel/aarch64 | wheel/x86_64 | program/aarch64 | program/x86_64) ;; *) usage ;; esac
target="$arch-apple-darwin"
mkdir -p "$3"
out=$(cd "$3" && pwd)
cd "$(dirname "$0")/.."

rustup target add "$target"
case "$kind" in
  wheel)
    maturin build --release --locked --zig --target "$target" -m python/Cargo.toml --out "$out"
    ;;
  program)
    app=my-maven-project/rust/app
    # Rust strips it here: a Mac refuses an arm64 program whose signature broke afterwards.
    (cd "$app" && CARGO_PROFILE_RELEASE_STRIP=symbols cargo-zigbuild zigbuild --release --locked --target "$target")
    cp "${CARGO_TARGET_DIR:-$app/target}/$target/release/cliq" "$out/cliq"
    ;;
esac
