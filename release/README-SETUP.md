# CLIQ Installation Guide

This guide will help you install CLIQ on your system so you can run `cliq "file.cliq"` from anywhere.

## System Requirements

- **Java 22 or higher** - Required to run the CLIQ jar file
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

### Windows
1. Create directory: `C:\Program Files\CLIQ`
2. Copy `cliq-cli.jar` to that directory
3. Copy `cliq.bat` to `C:\Windows\System32\`
4. Add `C:\Program Files\CLIQ` to your system PATH

### Linux (System-wide)
```bash
sudo mkdir -p /opt/cliq
sudo cp cliq-cli.jar /opt/cliq/
sudo cp cliq /usr/local/bin/
sudo chmod +x /usr/local/bin/cliq
```

### Linux (User)
```bash
mkdir -p ~/.local/share/cliq
cp cliq-cli.jar ~/.local/share/cliq/
mkdir -p ~/.local/bin
cp cliq ~/.local/bin/
chmod +x ~/.local/bin/cliq

# Add to PATH (add to ~/.bashrc or ~/.zshrc)
echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.bashrc
source ~/.bashrc
```

## Usage

After installation, you can use CLIQ from anywhere:

```bash
cliq "your-file.cliq"
```

### With additional arguments:
```bash
cliq "your-file.cliq" --some-arg
```

## Features

- **Global command**: Use `cliq` from any directory
- **Version management**: New installations overwrite previous versions
- **Cross-platform**: Works on Windows and Linux
- **Error handling**: Clear error messages for missing dependencies

## Troubleshooting

### "Java not found"
- Install Java 22 or higher
- Ensure Java is in your system PATH

### "command not found: cliq"
- **Windows**: Restart command prompt or check PATH
- **Linux**: Ensure the wrapper script is in a directory that's in your PATH
- **Linux user install**: Make sure you've added `~/.local/bin` to your PATH

### "Permission denied"
- **Windows**: Run setup as administrator
- **Linux**: Use `sudo` for system-wide installation or check file permissions

## File Structure

After installation, your system will have:

**Windows:**
```
C:\Program Files\CLIQ\
└── cliq-cli.jar

C:\Windows\System32\cliq.bat
```

**Linux (System-wide):**
```
/opt/cliq/
└── cliq-cli.jar

/usr/local/bin/cliq
```

**Linux (User):**
```
~/.local/share/cliq/
└── cliq-cli.jar

~/.local/bin/cliq
```

## Uninstallation

### Windows
1. Delete `C:\Program Files\CLIQ` directory
2. Delete `C:\Windows\System32\cliq.bat`
3. Remove `C:\Program Files\CLIQ` from system PATH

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
