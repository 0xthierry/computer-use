#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out_dir="${1:-$repo_root/target/helper}"
source_dir="$repo_root/helper/ComputerUseHelper/Sources/ComputerUseHelper"
mkdir -p "$out_dir"

mapfile -t swift_sources < <(find "$source_dir" -name '*.swift' -type f | sort)

swiftc \
  -target arm64-apple-macosx15.0 \
  "${swift_sources[@]}" \
  -o "$out_dir/ComputerUseHelper"

echo "$out_dir/ComputerUseHelper"
