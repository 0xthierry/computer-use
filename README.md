# computer-use

`computer-use` is a macOS 15+ desktop automation CLI built with a Rust CLI/daemon and a native Swift helper. It uses real macOS APIs for app discovery, Accessibility snapshots/actions, screenshots, keyboard/mouse input, sessions, refs, approvals, and JSON output.

This project intentionally does **not** implement MCP.

## Current architecture

```text
computer-use Rust CLI
  -> Rust Unix-domain-socket daemon/session manager
    -> Swift native helper
      -> NSWorkspace + AXUIElement + ScreenCaptureKit + CGEvent
```

SwiftPM is currently blocked on this host by a Command Line Tools manifest issue, so helper validation uses direct `swiftc`:

```bash
scripts/build-helper-swiftc.sh
```

## Build and validate

```bash
cargo build --workspace
scripts/build-helper-swiftc.sh
cargo test --workspace
scripts/quality.sh
```

Gated real macOS E2E tests require explicit opt-in and local permissions:

```bash
COMPUTER_USE_E2E=1 scripts/e2e.sh
```

## Permissions

The helper needs macOS permissions for real app control:

```bash
computer-use permissions status --json
computer-use permissions open accessibility
computer-use permissions open screen-recording
```

You can also trigger the Screen Recording prompt directly:

```bash
target/helper/ComputerUseHelper request-screen-capture
```

## Basic usage

```bash
computer-use apps --json
computer-use open TextEdit --json
computer-use snapshot --app TextEdit -i --json
computer-use click @e1 --json
computer-use keyboard type "hello" --json
computer-use screenshot target/shot.png --json
computer-use doctor --json
```

Refs such as `@e1` come from the latest `snapshot`. Mutating actions invalidate refs, so run a fresh snapshot before the next action.

## Safety

- macOS only; no network required.
- Prefer Accessibility refs over raw coordinates.
- Tests avoid destructive/external actions.
- E2E tests close apps they started and avoid closing apps that were already running.
- App approvals and allowed/denied app policy are managed by the daemon.

## Skills

Bundled usage instructions are available through:

```bash
computer-use skills list --json
computer-use skills get core --json
computer-use skills get textedit --json
computer-use skills get calculator --json
```
