# Security policy

## Supported versions

Security fixes go into the latest release (the newest `vX.Y.Z` tag, the matching `cliq-lang`
wheel on PyPI and the current VS Code extension). Older releases are not patched; upgrade first.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's private report instead:
**Security tab > Report a vulnerability** on <https://github.com/7Abdoman7/CLIQLang/security>.
Include the CLIQ version (`cliq --version`), your platform, and the smallest circuit or command
that shows the problem.

What counts as a security problem here:

- the `cliq` binary or the Python package doing something unsafe with a crafted `.cliq` or
  `.qasm` file (memory unsafety, a crash that should be an error, reading or writing files it
  was not asked to);
- the hardware commands (`cliq run --device`, `cliq login`, `cliq job`) leaking a credential into
  output, logs, error messages or files, or submitting a job without the confirmation prompt;
- the build and release workflows publishing something they should not.

You can expect an acknowledgement within a week and a fix or a clear answer as soon as the
problem is understood. Credit is given in the changelog if you want it.

## Credentials

CLIQ reads provider credentials only from the environment or an owner-only `credentials.json`
in its settings folder, shows them only as `****1234`, and strips them from error messages.
Never paste a real token into an issue; `cliq doctor` is safe to share.
