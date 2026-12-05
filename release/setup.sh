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

# Check if Java is installed
if ! command -v java &> /dev/null; then
    echo "ERROR: Java is not installed or not in PATH."
    echo "Please install Java 22 or higher:"
    echo "  Ubuntu/Debian: sudo apt install openjdk-22-jdk"
    echo "  Fedora: sudo dnf install java-22-openjdk-devel"
    echo "  Arch: sudo pacman -S jdk22-openjdk"
    exit 1
fi

echo "Java found successfully: $(java -version 2>&1 | head -n 1)"

# Create installation directory
echo "Creating installation directory: $INSTALL_DIR"
if [[ $INSTALL_MODE == "system" ]]; then
    mkdir -p "$INSTALL_DIR"
else
    mkdir -p "$(dirname "$INSTALL_DIR")"
    mkdir -p "$INSTALL_DIR"
fi

# Copy files
echo "Copying CLIQ files..."
if [[ ! -f "cliq-cli.jar" ]]; then
    echo "ERROR: cliq-cli.jar not found in current directory."
    echo "Make sure the jar file is in the same directory as this setup script."
    exit 1
fi

cp "cliq-cli.jar" "$INSTALL_DIR/"

# Set proper permissions
chmod 755 "$INSTALL_DIR"
chmod 644 "$INSTALL_DIR"/*.jar

# Create wrapper script
echo "Creating CLIQ wrapper script..."
cat > "$WRAPPER_PATH" << 'WRAPPER_EOF'
#!/bin/bash

set -euo pipefail

# Check if file argument is provided
if [[ $# -lt 1 ]]; then
    echo "Usage: cliq \"file.cliq\" [args...]"
    exit 1
fi

# Determine installation directory
if [[ -d "/opt/cliq" ]]; then
    CLIQ_DIR="/opt/cliq"
elif [[ -d "$HOME/.local/share/cliq" ]]; then
    CLIQ_DIR="$HOME/.local/share/cliq"
else
    echo "ERROR: CLIQ installation not found. Please run setup again."
    exit 1
fi

JAR_FILE="$CLIQ_DIR/cliq-cli.jar"
INPUT_FILE="$1"
shift

# Check if input file exists
if [[ ! -f "$INPUT_FILE" ]]; then
    echo "ERROR: Input file not found: $INPUT_FILE"
    exit 1
fi

# Check if jar file exists
if [[ ! -f "$JAR_FILE" ]]; then
    echo "ERROR: CLIQ jar file not found: $JAR_FILE"
    echo "Please run setup again."
    exit 1
fi

# Run CLIQ
java -jar "$JAR_FILE" "$INPUT_FILE" "$@"
WRAPPER_EOF

chmod +x "$WRAPPER_PATH"

echo ""
echo "Installation completed successfully!"
echo ""
echo "Installation details:"
echo "  Mode: $INSTALL_MODE"
echo "  Directory: $INSTALL_DIR"
echo "  Wrapper: $WRAPPER_PATH"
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
