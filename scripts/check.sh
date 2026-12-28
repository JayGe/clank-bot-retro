#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$PATH" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}"
cargo fmt --all --check
cargo clippy --workspace --all-targets --quiet -- -D warnings
cargo test --workspace --quiet
fresh="$(mktemp)"
trap 'rm -f "$fresh"' EXIT
scripts/firmware-build.sh "$fresh"
cmp "$fresh" firmware/clank-motors.uf2 || { echo "Run scripts/firmware-build.sh and commit the new motor file."; exit 1; }
cd firmware
cargo fmt --check
cargo clippy --release --quiet -- -D warnings
