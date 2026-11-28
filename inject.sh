#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INJECTOR="$SCRIPT_DIR/lancet"
DLL="$SCRIPT_DIR/target/x86_64-pc-windows-msvc/release/pg3d_internal.dll"
PROCESS="Pixel Gun 3D.exe"

if [[ ! -x "$INJECTOR" ]]; then
    echo "Error: lancet binary not found at $INJECTOR" >&2
    exit 1
fi

if [[ ! -f "$DLL" ]]; then
    echo "Error: DLL not found at $DLL" >&2
    echo "Build it first with: cargo xwin build --release --target x86_64-pc-windows-msvc" >&2
    exit 1
fi

exec "$INJECTOR" -p "$PROCESS" -d "$DLL" -m lla "$@"
