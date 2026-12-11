#!/usr/bin/env bash
# install-global.sh - build CLIQ (release) and make `cliq` runnable from any terminal.
# Usage: ./install-global.sh
# Symlinks the built binary to ~/.local/bin/cliq and adds ~/.local/bin to PATH in
# ~/.bashrc / ~/.zshrc if missing. Safe to re-run. Rebuilds update the command in place.
# For a system-wide install instead: sudo ln -sf "<repo>/my-maven-project/rust/app/target/release/cliq" /usr/local/bin/cliq
# Or skip the clone: cargo install --git https://github.com/7Abdoman7/CLIQLang cliq
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$REPO_DIR/my-maven-project/rust/app"
BIN="$APP_DIR/target/release/cliq"
BIN_DIR="$HOME/.local/bin"

command -v cargo >/dev/null || { echo "cargo not found: install Rust from https://rustup.rs" >&2; exit 1; }

echo "Building CLIQ (release)..."
cargo build --release --manifest-path "$APP_DIR/Cargo.toml"

mkdir -p "$BIN_DIR"
ln -sfn "$BIN" "$BIN_DIR/cliq"
echo "Linked $BIN_DIR/cliq -> $BIN"

PATH_LINE='export PATH="$HOME/.local/bin:$PATH"'
for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
  [[ -f $rc ]] || continue
  if grep -qs '\.local/bin' "$rc"; then
    echo "$rc already puts ~/.local/bin on PATH"
  else
    printf '\n# Added by CLIQ install-global.sh\n%s\n' "$PATH_LINE" >> "$rc"
    echo "Added ~/.local/bin to PATH in $rc"
  fi
done

case ":$PATH:" in
  *":$BIN_DIR:"*) echo "Done. Try: cliq <file.cliq>" ;;
  *) echo "Done. Open a new terminal (or: source ~/.bashrc / ~/.zshrc), then run: cliq <file.cliq>" ;;
esac
