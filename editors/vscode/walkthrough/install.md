# Install `cliq`

The extension highlights `.cliq` files with no setup. To run circuits and get diagnostics, hover
text and completion, put the `cliq` command on your PATH.

**Prebuilt:** download the archive for your platform from the
[releases page](https://github.com/7Abdoman7/CLIQLang/releases), unpack it, and copy `cliq` (`cliq.exe` on
Windows) to a folder on your PATH.

**With Rust:**

```
cargo install --git https://github.com/7Abdoman7/CLIQLang cliq
```

Check it works:

```
cliq --version
```

If `cliq` lives somewhere else, set **CLIQ › Server: Path** in the settings.
