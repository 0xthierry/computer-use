# computer-use implementation plan

This plan follows the user decisions: Cargo distribution, Rust CLI plus Swift macOS helper, macOS 15+, dev/unsigned first, full product direction, and **no MCP**.

## Phase 1 — command/config scaffold

- Create Cargo workspace.
- Publishable CLI package name: `computer-use`.
- Shared core crate for config, output envelopes, policy enums, helper protocol types, and doctor checks.
- Define full command schema matching the desired agent-browser-like UX.
- Return explicit `not_implemented` errors for helper-backed commands until the daemon/helper path exists.
- Add Swift helper package with macOS 15 target and permission-status probe.
- Add repeatable validation (`cargo test`, `swift build` when SwiftPM is healthy, and `scripts/build-helper-swiftc.sh` for direct helper-source validation).

## Phase 2 — local Swift helper prototype

- Package helper as an LSUIElement `.app` with stable bundle identifier.
- Implement helper commands:
  - list running apps via `NSWorkspace.shared.runningApplications`;
  - resolve/launch/activate app by name or bundle ID;
  - check/request Accessibility and Screen Recording permissions;
  - print a bounded Accessibility tree for the frontmost app.
- Keep helper unsigned/ad-hoc signed for development.

## Phase 3 — Rust daemon and IPC

- Add a daemon process and Unix-domain-socket JSON protocol.
- CLI starts daemon on demand.
- Daemon starts/monitors helper.
- Implement sessions, default socket paths, idle timeout, config layering, and stale socket cleanup.
- Keep the helper protocol separate from any external agent protocol; no MCP.

## Phase 4 — snapshots, refs, screenshots

- Build Accessibility tree traversal with limits, visibility filtering, and interactive filtering.
- Assign `@eN` refs per snapshot.
- Capture screenshots with ScreenCaptureKit.
- Store screenshot metadata and coordinate spaces.
- Implement annotated screenshots using the same refs.
- Expire refs after timeout and after mutating actions.

## Phase 5 — actions

- Implement `click`, `focus`, `fill`, `set-value`, `type`, `press`, `scroll`, `drag`, `action`, and raw mouse commands.
- Prefer AX actions/value mutation where supported.
- Fall back to CGEvent input with explicit coordinate conversion.
- Return action method metadata and invalidated snapshot IDs.

## Phase 6 — approvals and safety policy

- Implement session and persistent app approvals.
- Enforce allowed/denied app config.
- Add confirmation gates for `external_send`, `purchase`, `destructive`, `credential`, and `system_settings` action categories.
- Add audit log with no secret capture.
- Add content-boundary output mode for app-visible text.

## Phase 7 — install, packaging, signing

- Implement `computer-use install` for helper bundle placement.
- Add dev ad-hoc signing flow.
- Add `doctor` checks for helper signature, bundle ID, permissions, daemon, app enumeration, screenshot test, and writable paths.
- Later add Developer ID signing and notarization.

## Phase 8 — full UX features

- Implement JSON `batch` mode and string command batch mode.
- Add `session` management commands.
- Add bundled app instruction/skill files and `skills list|get`.
- Add optional dashboard/streaming after core control is reliable.
