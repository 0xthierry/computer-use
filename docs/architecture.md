# computer-use architecture

`computer-use` is a Cargo-distributed macOS automation CLI. It intentionally does **not** expose or implement MCP.

## Target stack

```text
computer-use Rust CLI
  -> Rust daemon/session manager (planned)
    -> Swift LSUIElement helper app
      -> macOS Accessibility + ScreenCaptureKit + CGEvent/AppKit
```

## Workspace layout

```text
Cargo.toml
crates/
  computer-use-cli/      # published package `computer-use`, binary `computer-use`
  computer-use-core/     # shared config, protocol, policy, output, doctor types
helper/
  ComputerUseHelper/     # Swift package now; LSUIElement .app bundling next
```

## Core principles

- macOS 15+ only.
- Unsigned/dev-only helper first; code signing/notarization comes later.
- Fresh `snapshot` before mutating actions.
- Prefer accessibility refs (`@eN`) and AX actions over raw coordinates.
- Keep approvals and destructive/external-action policy in the command model from day one.
- Use JSON responses consistently for agent callers.
- No MCP compatibility mode, server, or transport.

## Current scaffold

The Rust CLI currently defines the intended public command schema and returns a clear `not_implemented` error for commands that require the daemon/helper execution path. Implemented commands are:

- `computer-use doctor [--json]`
- `computer-use config path|show [--json]`
- `computer-use permissions open accessibility|screen-recording`

The Swift helper currently exists as a SwiftPM executable target and can also be compiled directly with `scripts/build-helper-swiftc.sh` to report/request macOS permission status. It is not yet packaged as an `.app`, and the Rust CLI does not launch it yet. On the current host, SwiftPM itself is blocked by a Command Line Tools `PackageDescription` mismatch; direct `swiftc` compilation verifies the helper source.

## Next implementation boundary

The next useful boundary is a local helper protocol over stdio or Unix domain socket:

```json
{"method":"list_apps"}
{"method":"snapshot","params":{"app":"com.apple.TextEdit","interactive":true}}
{"method":"click","params":{"target":"@e1","button":"left","count":1}}
```

The daemon should own session state, ref expiry, approvals, and screenshot paths. The helper should own all direct macOS API calls.
