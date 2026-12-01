#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
selection="${1:-all}"
if [[ "$selection" == combat ]]; then selection=aim; fi
case "$selection" in
    all|config|fixtures|aim|automation|movement|visuals|math|world|sdk|architecture|tooling) ;;
    *) echo 'Usage: scripts/test.sh [all|aim|automation|movement|visuals|math|world|sdk|architecture|config|tooling|fixtures]' >&2; exit 2 ;;
esac

test_directory="$(mktemp -d /tmp/pg3d-tests.XXXXXX)"
trap 'rm -rf -- "$test_directory"' EXIT

if [[ "$selection" == all || "$selection" == config ]]; then
    cargo test --locked --offline --manifest-path tests/config/Cargo.toml --target-dir target/config-tests
fi
if [[ "$selection" == all || "$selection" == tooling ]]; then
    python3 -m unittest discover -s tests/tooling -p 'test_*.py'
fi
if [[ "$selection" == config || "$selection" == tooling ]]; then exit 0; fi

rustc --edition=2024 --crate-name pg3d_math --crate-type rlib src/unity/mod.rs -o "$test_directory/libpg3d_math.rlib"
for group in aim automation movement visuals math world sdk architecture; do
    if [[ "$selection" != all && "$selection" != fixtures && "$selection" != "$group" ]]; then continue; fi
    for suite in "tests/$group/suite.rs" "tests/$group/"*_fixture.rs; do
        if [[ ! -f "$suite" ]]; then continue; fi
        if [[ "$selection" == fixtures && "$suite" == */suite.rs && "$group" != architecture ]]; then continue; fi
        suite_name="${group}_$(basename -- "$suite" .rs)"
        rustc --edition=2024 --test "$suite" --extern "pg3d_math=$test_directory/libpg3d_math.rlib" -o "$test_directory/$suite_name"
        "$test_directory/$suite_name"
    done
done
