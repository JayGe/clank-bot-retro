#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
made_from() {
  git ls-files -co --exclude-standard firmware/src firmware/build.rs firmware/memory.x firmware/Cargo.toml firmware/Cargo.lock \
    firmware/.cargo crates/clank-motion crates/clank/examples/uf2.rs rust-toolchain.toml |
    LC_ALL=C sort | while read -r file; do shasum -a 256 "$file"; done | shasum -a 256 | cut -d ' ' -f 1
}
record=firmware/clank-motors.made-from
if [ "${1:-}" = --current ]; then
  [ "$(made_from)" = "$(cat "$record")" ] || { echo "Run scripts/firmware-build.sh and commit the new motor file."; exit 1; }
  exit
fi
(cd firmware && cargo build --release --quiet)
cargo run --quiet -p clank --example uf2 -- firmware/target/thumbv6m-none-eabi/release/clank-motors "${1:-firmware/clank-motors.uf2}"
[ -n "${1:-}" ] || made_from >"$record"
