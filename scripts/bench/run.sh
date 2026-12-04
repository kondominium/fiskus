#!/usr/bin/env bash
set -euo pipefail

mkdir -p target
cargo bench --no-run --bench tariff

if /usr/bin/time --version >/dev/null 2>&1; then
  /usr/bin/time -v -o target/bench-time.txt cargo bench --bench tariff
else
  /usr/bin/time -l cargo bench --bench tariff 2> >(tee target/bench-time.txt >&2)
fi
