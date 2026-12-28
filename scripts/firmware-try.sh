#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../firmware/emulator"
boot=node_modules/boot.ts
source=https://raw.githubusercontent.com/wokwi/rp2040js/main/demo/bootrom.ts
known=99f8a1f813ce3aa9415884de3fb6c5b962d3c6fa0394b05413ad3c7b3c39ec62
npm ci --ignore-scripts --silent
[ -f "$boot" ] || curl --retry 5 --retry-delay 5 -fsSL -o "$boot" "$source"
[ "$(shasum -a 256 "$boot" | cut -d ' ' -f 1)" = "$known" ] || { rm -f "$boot"; echo "The chip's boot file changed."; exit 1; }
node check.mjs "${1:-../clank-motors.uf2}" "$boot"
