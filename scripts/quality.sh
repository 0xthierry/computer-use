#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

json_output=0
if [[ "${1:-}" == "--json" ]]; then
  json_output=1
  shift
fi
if [[ $# -ne 0 ]]; then
  echo "usage: scripts/quality.sh [--json]" >&2
  exit 2
fi

log_dir="target/quality/latest"
rm -rf "$log_dir"
mkdir -p "$log_dir"

check_names=()
check_kinds=()
check_statuses=()
check_exit_codes=()
check_logs=()
check_hints=()
hard_failure=0

record_check() {
  check_names+=("$1")
  check_kinds+=("$2")
  check_statuses+=("$3")
  check_exit_codes+=("$4")
  check_logs+=("$5")
  check_hints+=("$6")
}

run_check() {
  local name="$1"
  local kind="$2"
  local log_file="$3"
  shift 3

  if [[ "$json_output" -eq 0 ]]; then
    echo "==> $name"
  fi

  set +e
  if [[ "$json_output" -eq 1 ]]; then
    "$@" >"$log_file" 2>&1
    local status=$?
  else
    "$@" 2>&1 | tee "$log_file"
    local status=${PIPESTATUS[0]}
  fi
  set -e

  if [[ "$status" -eq 0 ]]; then
    record_check "$name" "$kind" "pass" "$status" "$log_file" ""
    if [[ "$json_output" -eq 0 ]]; then
      echo "PASS: $name"
      echo
    fi
  else
    record_check "$name" "$kind" "fail" "$status" "$log_file" "See $log_file"
    if [[ "$kind" == "hard" ]]; then
      hard_failure=1
    fi
    if [[ "$json_output" -eq 0 ]]; then
      echo "FAIL: $name (exit $status, log: $log_file)"
      echo
    fi
  fi
}

skip_optional() {
  local name="$1"
  local hint="$2"
  record_check "$name" "optional" "missing" "127" "" "$hint"
  if [[ "$json_output" -eq 0 ]]; then
    echo "SKIP: $name is not installed. $hint"
    echo
  fi
}

run_check_quiet() {
  local name="$1"
  local kind="$2"
  local log_file="$3"
  shift 3

  if [[ "$json_output" -eq 0 ]]; then
    echo "==> $name"
  fi

  set +e
  "$@" >"$log_file" 2>&1
  local status=$?
  set -e

  if [[ "$status" -eq 0 ]]; then
    record_check "$name" "$kind" "pass" "$status" "$log_file" ""
    if [[ "$json_output" -eq 0 ]]; then
      echo "PASS: $name"
      echo
    fi
  else
    record_check "$name" "$kind" "fail" "$status" "$log_file" "See $log_file"
    if [[ "$kind" == "hard" ]]; then
      hard_failure=1
    fi
    if [[ "$json_output" -eq 0 ]]; then
      echo "FAIL: $name (exit $status, log: $log_file)"
      echo
    fi
  fi
}

run_optional_if_available() {
  local executable="$1"
  local name="$2"
  local hint="$3"
  local log_file="$4"
  shift 4

  if command -v "$executable" >/dev/null 2>&1; then
    run_check "$name" "optional" "$log_file" "$@"
  else
    skip_optional "$name" "$hint"
  fi
}

run_check "cargo fmt" "hard" "$log_dir/cargo-fmt.log" cargo fmt --all -- --check
run_check "cargo clippy" "hard" "$log_dir/cargo-clippy.log" cargo clippy --workspace --all-targets -- -D warnings
run_check "cargo test" "hard" "$log_dir/cargo-test.log" cargo test --workspace
run_check "Swift helper direct build" "hard" "$log_dir/swift-helper-build.log" scripts/build-helper-swiftc.sh
run_check_quiet "metrics" "hard" "$log_dir/metrics.log" python3 scripts/metrics.py --json

metrics_json="$log_dir/metrics.log"

run_optional_if_available \
  cargo-llvm-cov \
  "cargo llvm-cov summary" \
  "Install with: cargo install cargo-llvm-cov" \
  "$log_dir/cargo-llvm-cov.log" \
  cargo llvm-cov --workspace --all-targets --summary-only

run_optional_if_available \
  cargo-audit \
  "cargo audit" \
  "Install with: cargo install cargo-audit" \
  "$log_dir/cargo-audit.log" \
  cargo audit --no-fetch --stale

run_optional_if_available \
  cargo-deny \
  "cargo deny" \
  "Install with: cargo install cargo-deny" \
  "$log_dir/cargo-deny.log" \
  cargo deny check --disable-fetch

run_optional_if_available \
  cargo-machete \
  "cargo machete" \
  "Install with: cargo install cargo-machete" \
  "$log_dir/cargo-machete.log" \
  cargo machete

quality_json="$log_dir/quality.json"

# Build final JSON with a small Python helper fed by line-delimited check records.
checks_tsv="$log_dir/checks.tsv"
: >"$checks_tsv"
for i in "${!check_names[@]}"; do
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
    "${check_names[$i]}" \
    "${check_kinds[$i]}" \
    "${check_statuses[$i]}" \
    "${check_exit_codes[$i]}" \
    "${check_logs[$i]}" \
    "${check_hints[$i]}" >>"$checks_tsv"
done

python3 scripts/quality_report.py \
  --checks-tsv "$checks_tsv" \
  --metrics-json "$metrics_json" \
  --quality-json "$quality_json"

if [[ "$json_output" -eq 1 ]]; then
  cat "$quality_json"
else
  echo "Computer Use Quality Gate"
  echo "========================="
  if [[ "$hard_failure" -eq 0 ]]; then
    echo "Status: PASS"
  else
    echo "Status: FAIL"
  fi
  echo

  python3 scripts/quality_report.py \
    --checks-tsv "$checks_tsv" \
    --metrics-json "$metrics_json" \
    --quality-json "$quality_json" \
    --human
  echo
  echo "Detailed JSON: $quality_json"
fi

if [[ "$hard_failure" -ne 0 ]]; then
  exit 1
fi
