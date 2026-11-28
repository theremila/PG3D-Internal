#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
test_directory="$(mktemp -d /tmp/pg3d-check.XXXXXX)"
trap 'rm -rf -- "$test_directory"' EXIT

cargo fmt --check
rustc --edition=2024 --test tests/pure.rs -o "$test_directory/pure"
"$test_directory/pure"
rustc --edition=2024 --test tests/architecture.rs -o "$test_directory/architecture"
"$test_directory/architecture"
rustc --edition=2024 --test tests/native_signatures.rs -o "$test_directory/native_signatures"
"$test_directory/native_signatures"
cargo xwin clippy --release --target x86_64-pc-windows-msvc -- -D warnings
cargo xwin build --release --target x86_64-pc-windows-msvc
