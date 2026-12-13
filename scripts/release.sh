#!/usr/bin/env bash
# Thin wrapper; the work is in release.py (standard library only). See RELEASING.md.
set -euo pipefail
exec python3 "$(dirname "${BASH_SOURCE[0]}")/release.py" "$@"
