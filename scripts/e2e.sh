#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

if [[ "${COMPUTER_USE_E2E:-}" != "1" ]]; then
  echo "SKIP: gated E2E tests are disabled. Set COMPUTER_USE_E2E=1 to run them."
  exit 0
fi

echo "==> Building Rust workspace"
cargo build --workspace

echo "==> Building Swift helper with direct swiftc script"
scripts/build-helper-swiftc.sh target/helper

echo "==> Running gated E2E tests"
COMPUTER_USE_E2E=1 cargo test --workspace --test e2e -- --nocapture

echo "PASS: gated E2E smoke tests completed"
