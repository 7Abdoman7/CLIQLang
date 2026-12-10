#!/bin/bash
# Builds the CLIQ binary from source (needs Rust: https://rustup.rs) and puts it in release/bin/.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$SCRIPT_DIR/../my-maven-project/rust/app"

if ! command -v cargo &> /dev/null; then
    echo "ERROR: cargo (Rust) is not installed or not in PATH."
    echo "Install Rust from https://rustup.rs, then run this script again."
    exit 1
fi

cargo build --release --manifest-path "$APP_DIR/Cargo.toml"
mkdir -p "$SCRIPT_DIR/bin"
cp "$APP_DIR/target/release/cliq-1-0-0-cli" "$SCRIPT_DIR/bin/cliq"
chmod 755 "$SCRIPT_DIR/bin/cliq"
echo "Built $SCRIPT_DIR/bin/cliq"
