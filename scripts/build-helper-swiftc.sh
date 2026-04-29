#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out_dir="${1:-$repo_root/target/helper}"
mkdir -p "$out_dir"

swiftc \
  -target arm64-apple-macosx15.0 \
  "$repo_root/helper/ComputerUseHelper/Sources/ComputerUseHelper/main.swift" \
  -o "$out_dir/ComputerUseHelper"

echo "$out_dir/ComputerUseHelper"
