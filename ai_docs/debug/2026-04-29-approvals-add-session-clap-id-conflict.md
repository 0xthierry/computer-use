# Debug investigation: approvals add clap session id conflict

Date: 2026-04-29
Environment: macOS 26.4.1 arm64, Rust 1.94.1, `computer-use` CLI E2E tests

## Symptom

Expected: `computer-use approvals add com.apple.TextEdit --persist --json` should parse and return the current helper-backed `not_implemented` JSON error with exit code 2.

Actual: the process panics with exit code 101:

```text
thread 'main' panicked at crates/computer-use-cli/src/main.rs:18:14:
Mismatch between definition and access of `session`. Could not downcast to alloc::string::String, need to downcast to bool
```

## Reproduction

Command:

```bash
COMPUTER_USE_E2E=1 cargo test --workspace --test e2e -- --nocapture
```

Failing test case:

```text
approvals add should return exit 2 while helper-backed execution is not implemented
args: ["approvals", "add", "com.apple.TextEdit", "--persist", "--json"]
```

Manual minimal reproduction is the same CLI invocation:

```bash
cargo run -q -p computer-use -- approvals add com.apple.TextEdit --persist --json
```

## Root cause

The CLI has two clap arguments with the same generated id `session`:

- global `Cli::session: String`, exposed as `--session <SESSION>`;
- nested `ApprovalsCommand::Add { session: bool, ... }`, exposed as `--session` approval-scope flag.

Clap stores matches by argument id. The nested boolean flag collides with the global string arg id, so generated access for `Cli::session` tries to downcast a bool as a String and panics.

## Fix plan

Initial attempted fix: give the nested approvals flag a distinct Rust/clap id while preserving the public long flag `--session`.

Result: insufficient. Clap rejects duplicate long option names in the same command when a global option also uses `--session`:

```text
Command add: Long option names must be unique for each argument, but '--session' is in use by both 'approval_session' and 'session'
```

Final scaffold fix: rename the approval-scope flag to `--session-approval`, leaving the global `--session <SESSION>` unchanged. This avoids a runtime panic and makes the CLI schema internally valid. A future UX pass can revisit approval scope naming before behavior is implemented.

## Verification

Pending after final fix:

- `COMPUTER_USE_E2E=1 cargo test --workspace --test e2e -- --nocapture`
- `cargo test --workspace`
