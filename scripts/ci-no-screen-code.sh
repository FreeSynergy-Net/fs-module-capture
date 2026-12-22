#!/usr/bin/env bash
# Red when the release build of the service would carry screen code (xcap). The release (fs-tool-release, cargo_build) runs
#   cargo build --release --locked --target <triple> -p fs-module-capture-service --bin fs-capture-service     (no --features)
set -euo pipefail
cd "$(dirname "$0")/.."
r=.github/workflows/release.yml
if ! grep -qx ' *binaries: fs-capture-service' "$r" || ! grep -qx ' *cargo-package: fs-module-capture-service' "$r" || grep -qE '^ *features:' "$r"; then
  echo "::error::release.yml changed its build call: adjust scripts/ci-no-screen-code.sh"; exit 1
fi
for t in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-msvc; do
  tree=$(cargo tree --locked -p fs-module-capture-service --target "$t" -e normal,build --prefix none)
  grep -q '^fs-module-capture ' <<<"$tree" || { echo "::error::$t: unexpected dependency tree"; exit 1; }
  if grep -E '^[a-z_-]*xcap' <<<"$tree"; then echo "::error::$t: xcap is in the release build of fs-capture-service"; exit 1; fi
  echo "$t: no xcap in the release build of fs-capture-service"
done
