# computer-use

`computer-use` is a macOS 15+ desktop automation CLI. It is built as a Rust command-line app with an on-demand Rust daemon/session manager and a native Swift helper that calls macOS APIs directly.

> **Warning**
> This project is experimental. It can control local desktop apps, type text, click UI elements, and take screenshots when macOS permissions are granted. Use it at your own risk, test it only on safe local workflows, and do not point it at sensitive, destructive, financial, credential, or externally visible actions unless you fully understand what it will do.

The project intentionally does **not** implement MCP: no MCP mode, server, transport, tests, or docs are part of the product surface.

## Vibe-coded, with guardrails

This project was vibe-coded with AI assistance. The goal was to move quickly while keeping enough guardrails in place to avoid the usual failure modes of vibe-coded projects: giant files, untested behavior, fake mocks, regressions, and code that only works in the agent transcript.

The guardrails used here were:

- **Complexity limits:** `scripts/metrics.py` fails when files, functions, or branch complexity get too large. This forced the CLI, daemon, protocol, and Swift helper into smaller modules instead of one big generated blob.
- **A single quality gate:** `scripts/quality.sh` is the final handoff check. It runs formatting, clippy, the Rust test suite, direct Swift helper compilation, and metrics.
- **Typed boundaries:** the CLI, daemon, and helper communicate through explicit JSON protocol types and standard JSON success/error envelopes instead of ad hoc strings.
- **Unit and integration tests:** small tests cover protocol serialization, ref parsing, argument validation, approvals, config/env merging, policy checks, batch parsing, skills, daemon responses, and CLI JSON contracts.
- **Real gated E2E tests:** the most important guardrail is that core behavior is tested against a real macOS computer, not mocks. With `COMPUTER_USE_E2E=1`, tests build the helper, run the actual CLI, call real macOS APIs, open real local apps, inspect real Accessibility trees, type into TextEdit, and capture screenshots when Screen Recording is granted.
- **No fake success:** if macOS permissions are missing, E2E tests skip with a clear reason instead of pretending the integration worked.
- **Safe E2E behavior:** tests avoid network and destructive actions, skip unsafe mutation if an app was already running, and close apps they started.

So the methodology was: vibe-code the implementation, but require repeatable evidence at multiple levels—unit tests, CLI contract tests, direct helper compilation, metrics, and real-computer E2E tests—before considering the work done.

## Status

Current implementation:

- Rust CLI command schema and JSON output envelopes.
- On-demand Unix-domain-socket Rust daemon.
- Daemon-owned sessions, current target app, ref cache/expiry, screenshot paths, and app approvals.
- Swift helper commands using real macOS APIs:
  - `NSWorkspace` for running app discovery, open, and activation;
  - `AXUIElement` for snapshots, refs, focus, value setting, actions, and element state;
  - `ScreenCaptureKit` for screenshots when Screen Recording is granted;
  - `CGEvent` plus safe pasteboard fallback for mouse/keyboard/text input.
- Gated real E2E tests for helper status, apps, TextEdit open/snapshot/type, and screenshots.
- Quality gate passing locally.

Known limits:

- macOS only; target minimum is macOS 15.
- Development/unsigned helper only. Notarized release packaging is future work.
- SwiftPM is blocked on this host by a Command Line Tools `PackageDescription` mismatch. Use `scripts/build-helper-swiftc.sh` for helper validation until the host toolchain is fixed. See `docs/swiftpm-blocker.md`.
- `screenshot --annotate` draws basic boxes/labels for refs from the latest fresh snapshot; `stream` and `dashboard` remain intentionally clean `not_implemented` optional future features.

## Architecture

```text
computer-use Rust CLI
  -> Rust Unix-domain-socket daemon/session manager
    -> Swift native helper process over JSON stdin/stdout
      -> NSWorkspace + AXUIElement + ScreenCaptureKit + CGEvent/AppKit
```

The CLI starts the daemon on demand. The daemon listens on a local Unix-domain socket, stores session state, and invokes the Swift helper for platform operations. The helper is not a mock and does not perform network operations.

## Install/build for development

```bash
cargo build --workspace
scripts/build-helper-swiftc.sh
```

Install a development helper app bundle to the configured helper path:

```bash
computer-use install --json
```

By default the helper bundle path is:

```text
~/Library/Application Support/computer-use/Computer Use Helper.app
```

You can also run against the direct helper binary built under `target/helper/ComputerUseHelper`; the CLI discovers it automatically when run from the repository, or you can set:

```bash
export COMPUTER_USE_HELPER_BIN="$PWD/target/helper/ComputerUseHelper"
```

## Permissions

The helper needs macOS Accessibility permission for UI traversal/actions and Screen Recording permission for screenshots.

Check status:

```bash
computer-use permissions status --json
```

Open Settings panes:

```bash
computer-use permissions open accessibility
computer-use permissions open screen-recording
```

Trigger permission requests:

```bash
computer-use permissions request accessibility --json
computer-use permissions request screen-recording --json
```

Direct helper screen-capture prompt:

```bash
target/helper/ComputerUseHelper request-screen-capture
```

After changing permissions, restart the daemon if needed:

```bash
pkill -f 'computer-use __daemon' || true
```

## Basic usage

```bash
computer-use apps --json
computer-use open TextEdit --json
computer-use open Brave --json
computer-use open --bundle-id com.brave.Browser --json
computer-use wait --app Brave --frontmost --timeout-ms 5000 --json
computer-use snapshot --app TextEdit -i --json
computer-use click @e1 --json
computer-use focus @e2 --json
computer-use keyboard type "hello" --json
computer-use screenshot target/shot.png --json
computer-use screenshot target/annotated.png --annotate --json
computer-use doctor --json
```

Refs such as `@e1` come from the latest `snapshot`. Refs are normalized internally as `e1`. Mutating actions invalidate the cached snapshot, so take a fresh snapshot before the next ref-targeted action. `screenshot --annotate` also requires a fresh snapshot so it can draw that snapshot's ref frames.

## Commands

Implemented command groups:

- App/session setup: `apps`, `open`, `activate`, `wait`, `session list|current|close`.
- Observation: `snapshot`, `screenshot`, `doctor`, `permissions status`.
- Element actions: `click`, `dblclick`, `rightclick`, `focus`, `fill`, `set-value`, `type`, `keyboard type`, `press`, `keydown`, `keyup`, `scroll`, `scrollintoview`, `drag`, `action`, `actions`.
- Element queries: `get text|value|attr|box`, `is enabled|focused|visible`.
- Raw mouse: `mouse move|down|up|click|wheel`.
- Safety/config: `approvals list|add|remove|clear`, `config path|show`.
- Automation helpers: `batch`, `install`, `skills list|get`.

Optional future features that currently return explicit `not_implemented` JSON errors:

- `stream *`
- `dashboard *`

## Generic agent workflow

App names are resolved generically, not browser-specifically. `open` and `activate` accept exact names, case-insensitive names, unambiguous partial names, explicit bundle ids, and explicit app paths:

```bash
computer-use open Brave --json
computer-use open 'Brave Browser' --json
computer-use open --bundle-id com.brave.Browser --json
computer-use activate --bundle-id com.brave.Browser --json
```

If multiple apps match, the command fails with `ambiguous_app` and includes app suggestions. If no app matches, it fails with `app_not_found` and any useful suggestions.

Generic waits help agents sequence app automation without app-specific modes:

```bash
computer-use wait --seconds 2 --json
computer-use wait --app Brave --frontmost --timeout-ms 5000 --json
computer-use wait --app TextEdit --running --json
```

A generic browser-like flow can be expressed with regular app primitives:

```bash
computer-use open Brave --json
computer-use wait --app Brave --frontmost --json
computer-use press Command+L --json
computer-use type 'pi.dev' --json
computer-use press Enter --json
```

## Batch mode

String commands:

```bash
computer-use batch \
  "open TextEdit" \
  "snapshot --app TextEdit -i" \
  "keyboard type 'hello'" \
  --json
```

JSON stdin:

```bash
printf '%s\n' '[["config","path"], ["skills","list"]]' | \
  computer-use batch --json-stdin --json
```

Batch stops on the first failed child command by default and returns a result array with each command's `success`, `data`, or `error`. Use `--continue-on-error` to run every command.

```bash
computer-use batch --json \
  "open Brave" \
  "wait --app Brave --frontmost --timeout-ms 5000" \
  "press Command+L" \
  "type pi.dev" \
  "press Enter" \
  "wait --seconds 2" \
  "screenshot /tmp/pi-dev.png"
```

## Approvals and app policy

Session approval is the default:

```bash
computer-use approvals add com.apple.TextEdit --json
computer-use approvals add com.apple.TextEdit --session-approval --json
computer-use approvals add com.apple.TextEdit --persist --json
computer-use approvals list --json
computer-use approvals remove com.apple.TextEdit --json
computer-use approvals clear --json
```

Persistent approvals are stored under:

```text
~/.computer-use/approvals.json
```

Allowed/denied app policy can be configured with config/env, for example:

```bash
COMPUTER_USE_ALLOWED_APPS=com.apple.TextEdit,com.apple.calculator computer-use apps --json
COMPUTER_USE_DENIED_APPS=com.apple.mail computer-use open Mail --json
```

## Skills

Bundled app-use guidance:

```bash
computer-use skills list --json
computer-use skills get core --json
computer-use skills get textedit --json
computer-use skills get calculator --json
```

## Validation

Default checks:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/build-helper-swiftc.sh
python3 scripts/metrics.py
scripts/quality.sh
```

Gated real E2E checks:

```bash
COMPUTER_USE_E2E=1 scripts/e2e.sh
```

The E2E tests use real macOS APIs and default local apps. They avoid network/destructive actions, close apps they started, and skip unsafe mutation if the app was already running before the test.

## Configuration

Default config path:

```bash
computer-use config path --json
computer-use config show --json
```

Useful environment variables include:

- `COMPUTER_USE_SESSION`
- `COMPUTER_USE_SCREENSHOT_DIR`
- `COMPUTER_USE_ALLOWED_APPS`
- `COMPUTER_USE_DENIED_APPS`
- `COMPUTER_USE_HELPER_PATH`
- `COMPUTER_USE_HELPER_BIN`
- `COMPUTER_USE_DAEMON_SOCKET`
- `COMPUTER_USE_REF_EXPIRY_MS`

## Repository layout

```text
Cargo.toml
crates/
  computer-use-cli/      # binary crate: computer-use
  computer-use-core/     # config, output, protocol, policy, doctor types
helper/
  ComputerUseHelper/     # Swift native helper source and app metadata
scripts/
  build-helper-swiftc.sh # direct helper build while SwiftPM is blocked
  quality.sh             # full local quality gate
docs/
  architecture.md
  implementation-plan.md
  quality.md
  swiftpm-blocker.md
```
