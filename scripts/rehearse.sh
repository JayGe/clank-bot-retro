#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null || PATH="$HOME/.orbstack/bin:$PATH"
command -v docker >/dev/null || { echo "This needs Docker or OrbStack."; exit 1; }
scripts/firmware-try.sh
mkdir -p target/rehearsal
docker run --rm --platform linux/arm64 -e CARGO_BUILD_JOBS -v "$PWD:/source:ro" -v "$PWD/target/rehearsal:/out" \
  -v clank-rehearsal-cargo:/home/clank/.cargo -v clank-rehearsal-rustup:/home/clank/.rustup \
  -v clank-rehearsal-target:/home/clank/clank/target -v clank-rehearsal-apt:/var/cache/apt \
  debian:trixie bash /source/scripts/rehearse-pi.sh
