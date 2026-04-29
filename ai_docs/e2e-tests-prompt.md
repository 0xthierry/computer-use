# Prompt: add real end-to-end tests for computer-use

You are working in `/Users/thierry/Work/Sideprojects/computer-use`.

Goal: add repeatable, gated end-to-end tests that prove the `computer-use` CLI works in a real macOS setting with the Rust CLI and Swift helper. This project must never implement MCP.

## Current project state

- Cargo workspace:
  - `crates/computer-use-cli` publishes binary `computer-use`
  - `crates/computer-use-core` holds config/output/protocol/policy/doctor types
- Swift helper:
  - `helper/ComputerUseHelper/Sources/ComputerUseHelper/main.swift`
  - SwiftPM is currently blocked by a local CLT/SwiftPM manifest mismatch; see `ai_docs/debug/2026-04-29-swift-package-macos-v15.md`
  - `scripts/build-helper-swiftc.sh` successfully compiles the helper directly with `swiftc`
- Existing validation:
  - `cargo test --workspace` passes
  - `scripts/build-helper-swiftc.sh` passes
  - direct helper `status` command returns real Accessibility and Screen Recording permission status
- Most helper-backed CLI commands currently return `not_implemented` until the daemon/helper path exists.

## Requirements for the E2E test design

1. Tests must be real, not mocked.
2. Tests must be gated so CI/dev machines without macOS permissions do not fail by default.
3. Use an explicit enable flag, for example `COMPUTER_USE_E2E=1`.
4. Use real macOS apps that are safe and installed by default, preferably TextEdit or Calculator.
5. Never send, purchase, delete, publish, or interact with external systems.
6. Do not depend on network.
7. Do not require MCP.
8. Avoid sleeping; use condition-based polling with timeouts.
9. Redact or avoid sensitive UI content in logs.
10. Tests should explain skip reasons clearly when permissions or environment are missing.

## Add E2E entrypoints

Add one or more named commands/scripts so future agents can rerun the proof:

```bash
cargo test --workspace
scripts/build-helper-swiftc.sh
COMPUTER_USE_E2E=1 cargo test --workspace --test e2e
```

If a shell wrapper is cleaner, add:

```bash
scripts/e2e.sh
```

It should:

- verify `COMPUTER_USE_E2E=1` or print a skip message;
- build the Rust CLI;
- build the Swift helper via `scripts/build-helper-swiftc.sh` until SwiftPM is fixed;
- run the E2E tests;
- print concrete pass/fail/skip status.

## Suggested E2E test cases

### 1. Helper permission status smoke test

Purpose: prove the test harness can execute the real Swift helper.

Steps:

1. Build helper with `scripts/build-helper-swiftc.sh`.
2. Run `target/helper/ComputerUseHelper status`.
3. Parse JSON.
4. Assert `success == true`.
5. Assert `data.accessibilityTrusted` is a boolean.
6. Assert `data.screenCapturePreflight` is a boolean.

This test may run without requiring permissions; it only reports status.

### 2. CLI doctor JSON contract

Purpose: prove public CLI JSON contract remains stable.

Steps:

1. Run `computer-use doctor --json` through `assert_cmd`.
2. Assert exit success.
3. Parse JSON.
4. Assert `success == true`.
5. Assert `data.checks` includes at least:
   - `macos_version`
   - `helper_app`
   - `accessibility_permission`
   - `screen_recording_permission`
   - `daemon`

### 3. Permission-gated real app smoke test (future-ready)

Purpose: define the real workflow that must pass once helper-backed commands are implemented.

Gate conditions:

- `COMPUTER_USE_E2E=1`
- macOS 15+
- Accessibility permission granted for the helper or invoking binary
- Screen Recording permission granted if screenshots are part of the test

Use TextEdit because it is safe.

Target workflow once implemented:

```bash
computer-use open TextEdit --json
computer-use snapshot --app TextEdit -i --json
computer-use click @<editable-text-ref> --json
computer-use keyboard type "computer-use e2e smoke" --json
computer-use snapshot --app TextEdit --json
```

Assertions:

- `open` succeeds and returns app metadata with a bundle id.
- `snapshot` returns a non-empty tree and refs.
- At least one editable text element is present.
- Typing succeeds via a real action method.
- Follow-up snapshot reflects text or focused editable state.

Because the implementation is not complete yet, initially mark this as `#[ignore]` or skip with a clear `not implemented yet` message. Do not write a fake passing test.

### 4. Screenshot-gated smoke test (future-ready)

Purpose: prove ScreenCaptureKit path in real environment.

Workflow once implemented:

```bash
computer-use screenshot --json
computer-use screenshot --annotate --json
```

Assertions:

- output file exists;
- image size > 0;
- JSON includes screenshot path, width, height, scale;
- annotated screenshot uses the same refs as the latest snapshot.

Skip if Screen Recording permission is not granted.

## Implementation guidance

- Prefer Rust integration tests in `crates/computer-use-cli/tests/e2e.rs` for CLI-level tests.
- Use `assert_cmd` and parse stdout/stderr as JSON with `serde_json`.
- Helper direct tests can use `std::process::Command` and the `scripts/build-helper-swiftc.sh` output path.
- Use helper functions like:
  - `e2e_enabled() -> bool`
  - `skip_if_not_e2e()`
  - `run_json_command(...) -> serde_json::Value`
  - `build_helper() -> PathBuf`
  - `macos_major_version() -> Option<u64>`
- Do not assume test order.
- Clean up any opened apps/documents if a test creates them.
- Put generated screenshots under `target/e2e/` so they are ignored by git.

## Acceptance criteria

- `cargo test --workspace` still passes by default.
- `scripts/build-helper-swiftc.sh` still passes.
- `COMPUTER_USE_E2E=1 cargo test --workspace --test e2e` either:
  - passes real smoke tests, or
  - skips permission/implementation-gated cases with explicit messages, without pretending unimplemented behavior works.
- The E2E tests document exact blockers for real app control.
- No MCP code, tests, fixtures, or command names are introduced.
