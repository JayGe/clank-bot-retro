#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../firmware"
cargo build --release --quiet
cd ..
cargo run --quiet -p clank --example uf2 -- firmware/target/thumbv6m-none-eabi/release/clank-motors "${1:-firmware/clank-motors.uf2}"
