#!/bin/bash

set -euo pipefail

echo "CLIQ Setup Script for Linux"
echo "============================"

# Check if running with appropriate permissions
if [[ $EUID -eq 0 ]]; then
    INSTALL_MODE="system"
    INSTALL_DIR="/opt/cliq"
    BIN_DIR="/usr/local/bin"
    WRAPPER_PATH="$BIN_DIR/cliq"
else
    INSTALL_MODE="user"
    INSTALL_DIR="$HOME/.local/share/cliq"
    BIN_DIR="$HOME/.local/bin"
    WRAPPER_PATH="$BIN_DIR/cliq"
    
    # Create user bin directory if it doesn't exist
    mkdir -p "$BIN_DIR"
    
    # Check if user bin is in PATH
    if ! echo "$PATH" | grep -q "$BIN_DIR"; then
        echo "WARNING: $BIN_DIR is not in your PATH"
        echo "Add the following line to your ~/.bashrc or ~/.zshrc:"
        echo "export PATH=\"\$PATH:$BIN_DIR\""
        echo ""
    fi
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Use the binary in bin/, or build it from source
if [[ ! -x "$SCRIPT_DIR/bin/cliq" ]]; then
    echo "No prebuilt binary in $SCRIPT_DIR/bin, building CLIQ from source..."
    "$SCRIPT_DIR/build.sh"
fi

# Install the binary
echo "Installing CLIQ to: $INSTALL_DIR"
mkdir -p "$INSTALL_DIR"
cp "$SCRIPT_DIR/bin/cliq" "$INSTALL_DIR/cliq"
chmod 755 "$INSTALL_DIR" "$INSTALL_DIR/cliq"
ln -sf "$INSTALL_DIR/cliq" "$WRAPPER_PATH"

echo ""
echo "Installation completed successfully!"
echo ""
echo "Installation details:"
echo "  Mode: $INSTALL_MODE"
echo "  Directory: $INSTALL_DIR"
echo "  Command: $WRAPPER_PATH"
echo ""

if [[ $INSTALL_MODE == "user" ]] && ! echo "$PATH" | grep -q "$BIN_DIR"; then
    echo "IMPORTANT: Add $BIN_DIR to your PATH:"
    echo "  echo 'export PATH=\"\$PATH:$BIN_DIR\"' >> ~/.bashrc"
    echo "  source ~/.bashrc"
    echo ""
fi

echo "You can now use CLIQ from anywhere:"
echo "  cliq \"your-file.cliq\""
echo ""
