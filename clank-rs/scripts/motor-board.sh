#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../motors"
rustup target add thumbv6m-none-eabi >/dev/null 2>&1
cargo build --release --quiet
cd ..
cargo run --quiet --example uf2 -- motors/target/thumbv6m-none-eabi/release/clank-motors "${1:-motors/clank-motors.uf2}"
