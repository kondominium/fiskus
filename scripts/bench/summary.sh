#!/usr/bin/env bash
set -euo pipefail

time_file="${1:-target/bench-time.txt}"
benchmark="target/criterion/assess/every_year_and_boundary/new/benchmark.json"
estimates="target/criterion/assess/every_year_and_boundary/new/estimates.json"

if [[ ! -f "$benchmark" || ! -f "$estimates" ]]; then
  echo "Benchmark result not found: $benchmark" >&2
  exit 1
fi

elements=$(jq '(.throughput.Elements // 1)' "$benchmark")
mean_ns=$(jq '.mean.point_estimate' "$estimates")
calls_per_second=$(awk "BEGIN { printf \"%.1f\", $elements * 1000000000 / $mean_ns / 1000000 }")

hardware=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || true)
if [[ -z "$hardware" && -f /proc/cpuinfo ]]; then
  hardware=$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | sed 's/^[[:space:]]*//' || true)
fi
if [[ -z "$hardware" ]]; then
  hardware=$(uname -m 2>/dev/null || echo "unknown hardware")
fi

memory=""
if [[ -f "$time_file" ]]; then
  max_rss_kb=$(awk '
    /Maximum resident set size \(kbytes\)/ { for (i=1; i<=NF; i++) if ($i ~ /^[0-9]+$/) val=$i; if (val != "") { print val; exit } }
    /^[[:space:]]*[0-9]+[[:space:]]+maximum resident set size$/ { print int($1 / 1024); exit }
  ' "$time_file")
  if [[ -n "${max_rss_kb:-}" ]]; then
    memory=$(awk "BEGIN { printf \"%.0f MB peak RSS\", $max_rss_kb / 1024 }")
  fi
fi

if [[ -n "$memory" ]]; then
  headline="## ${calls_per_second}M tax calculations per second on 1 thread, ${memory} (${hardware})"
else
  headline="## ${calls_per_second}M tax calculations per second on 1 thread (${hardware})"
fi

echo "$headline"
echo
echo "Shared CI runners vary from run to run. Read this as a trend, not as a fixed result."
