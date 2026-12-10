# CLIQ Installation Guide

This guide will help you install CLIQ on your system so you can run `cliq "file.cliq"` from anywhere.

## System Requirements

- **A prebuilt `cliq` binary in `bin/`**, or **Rust** (https://rustup.rs) so setup can build one
- **Windows** - Administrator privileges for installation
- **Linux** - Either root access (system-wide) or user permissions (user installation)

## Quick Installation

### Windows
1. Download and extract the CLIQ release package
2. Right-click on `setup.bat` and select "Run as administrator"
3. Follow the prompts
4. Restart your command prompt if needed

### Linux
**System-wide installation (requires root):**
```bash
sudo ./setup.sh
```

**User installation (no root required):**
```bash
./setup.sh
```

## Manual Installation

If the automated setup doesn't work, you can install manually:

First build the binary with `build.sh` (Linux) or `build.bat` (Windows), if `bin/` does not have one yet.

### Windows
1. Create directory: `C:\Program Files\CLIQ`
2. Copy `bin\cliq.exe` to that directory
3. Add `C:\Program Files\CLIQ` to your system PATH

### Linux (System-wide)
```bash
sudo mkdir -p /opt/cliq
sudo cp bin/cliq /opt/cliq/
sudo ln -sf /opt/cliq/cliq /usr/local/bin/cliq
```

### Linux (User)
```bash
mkdir -p ~/.local/share/cliq ~/.local/bin
cp bin/cliq ~/.local/share/cliq/
ln -sf ~/.local/share/cliq/cliq ~/.local/bin/cliq

# Add to PATH (add to ~/.bashrc or ~/.zshrc)
echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.bashrc
source ~/.bashrc
```

## Usage

After installation, you can use CLIQ from anywhere:

```bash
cliq "your-file.cliq"
```

### VQE mode:
```bash
cliq "your-file.cliq" --vqe
```

## Features

- **Global command**: Use `cliq` from any directory
- **Version management**: New installations overwrite previous versions
- **Cross-platform**: Works on Windows and Linux
- **Error handling**: Clear error messages for missing dependencies

## Troubleshooting

### "cargo (Rust) is not installed"
- There is no prebuilt binary in `bin/`, so setup tried to build one
- Install Rust from https://rustup.rs, or copy a prebuilt `cliq` binary into `bin/`

### "command not found: cliq"
- **Windows**: Restart command prompt or check PATH
- **Linux**: Ensure the `cliq` link is in a directory that's in your PATH
- **Linux user install**: Make sure you've added `~/.local/bin` to your PATH

### "Permission denied"
- **Windows**: Run setup as administrator
- **Linux**: Use `sudo` for system-wide installation or check file permissions

## File Structure

After installation, your system will have:

**Windows:**
```
C:\Program Files\CLIQ\
└── cliq.exe
```

**Linux (System-wide):**
```
/opt/cliq/
└── cliq

/usr/local/bin/cliq  (link to /opt/cliq/cliq)
```

**Linux (User):**
```
~/.local/share/cliq/
└── cliq

~/.local/bin/cliq  (link to ~/.local/share/cliq/cliq)
```

## Uninstallation

### Windows
1. Delete `C:\Program Files\CLIQ` directory
2. Remove `C:\Program Files\CLIQ` from system PATH

### Linux (System-wide)
```bash
sudo rm -rf /opt/cliq
sudo rm /usr/local/bin/cliq
```

### Linux (User)
```bash
rm -rf ~/.local/share/cliq
rm ~/.local/bin/cliq
```

## Support

For issues with CLIQ itself, please refer to the main documentation.
For installation issues, check the troubleshooting section above.
