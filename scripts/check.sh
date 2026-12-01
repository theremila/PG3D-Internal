#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
cargo fmt --check
mapfile -d '' test_sources < <(rg --files -0 tests -g '*.rs')
rustfmt --check --edition 2024 "${test_sources[@]}"
python3 scripts/check_sdk_compatibility.py
python3 scripts/sdk_reference.py --check
./scripts/test.sh
cargo xwin clippy --release --target x86_64-pc-windows-msvc -- -D warnings
cargo xwin build --release --target x86_64-pc-windows-msvc
