# computer-use implementation status and roadmap

This document reflects the current state after the first real helper-backed implementation. Project decisions remain: Cargo distribution, Rust CLI plus Rust daemon/session manager, Swift native macOS helper, macOS 15+, dev/unsigned first, and **no MCP**.

## Current status summary

Implemented:

- Cargo workspace with `computer-use` binary crate and `computer-use-core` shared crate.
- Refactored CLI modules for schema, argument parsing, dispatch, handlers, output, batch, install, skills, and daemon client/server code.
- On-demand Rust daemon using a local Unix-domain-socket JSON protocol.
- Swift helper JSON protocol over stdin/stdout.
- Helper-backed app discovery/open/activate, generic app waits, permission status/request, snapshots, screenshots, actions, element queries, raw mouse, keyboard/text input, approvals, sessions, batch mode, install, and bundled skills.
- Real macOS APIs for gated E2E behavior.
- Repeatable quality gate passing locally.

Not implemented by design/current scope:

- MCP of any kind.
- Optional `stream` and `dashboard` features.
- Release signing/notarization.
- Rich screenshot annotation overlays beyond the current basic ref/frame boxes and labels.
- Full semantic policy/audit engine for destructive/external UI content.

## Completed phases

### Phase 1 — command/config scaffold: done

Delivered:

- Workspace and crates.
- Full command schema.
- Core config, output envelopes, policy enums, protocol types, and doctor types.
- JSON error envelopes for runtime errors.
- Config defaults, JSON overlays, and env vars.
- Quality gate scripts and metrics.

### Phase 2 — Swift helper prototype: done

Delivered helper commands and APIs:

- status/permissions using `AXIsProcessTrusted`, `AXIsProcessTrustedWithOptions`, `CGPreflightScreenCaptureAccess`, and `CGRequestScreenCaptureAccess`;
- list regular running and installed apps via `NSWorkspace` and application-directory scanning;
- open/activate apps by exact, case-insensitive, unambiguous partial name, bundle identifier, or app path;
- bounded AX tree traversal;
- helper JSON request dispatch.

SwiftPM is still blocked by the host CLT issue. Direct `swiftc` validation is the supported path for now.

### Phase 3 — Rust daemon and IPC: done

Delivered:

- local Unix-domain-socket daemon protocol;
- CLI on-demand daemon start;
- stale socket handling;
- session map;
- current target app state;
- helper executable discovery;
- helper process invocation per daemon request;
- idle daemon shutdown.

### Phase 4 — snapshots, refs, screenshots: done for MVP

Delivered:

- snapshot output with app metadata, window metadata, tree text, refs map, and screenshot metadata when capture succeeds;
- `@eN` external refs and normalized `eN` daemon refs;
- ref expiry via config (`refExpiryMs` / `COMPUTER_USE_REF_EXPIRY_MS`);
- ref invalidation after mutating actions;
- ScreenCaptureKit screenshot capture using `SCScreenshotManager.captureImage(in:)` when Screen Recording is granted;
- absolute screenshot paths for user-provided screenshot outputs.

Remaining:

- richer screenshot annotation styling and placement beyond basic ref/frame boxes and labels;
- more complete coordinate-space metadata for multi-display/Retina edge cases;
- smarter refetch/fingerprinting for elements after UI changes.

### Phase 5 — actions: done for MVP

Delivered:

- `click`, `dblclick`, `rightclick`;
- `focus`;
- `fill`/`set-value`;
- `type` and `keyboard type`;
- `press`, `keydown`, `keyup`;
- `scroll`, `scrollintoview`;
- `drag`;
- secondary `action` and `actions`;
- `get text|value|attr|box`;
- `is enabled|focused|visible`;
- raw `mouse move|down|up|click|wheel`.

Implementation priority:

1. AX action/value mutation where supported.
2. Ref center/coordinate fallback.
3. CGEvent input.
4. Pasteboard + Command+V text fallback when direct Unicode CGEvents are unreliable for TextEdit-style rich text controls. The previous string clipboard is restored immediately.

### Phase 6 — approvals and safety policy: partially done

Delivered:

- session approvals;
- persistent approvals under `~/.computer-use/approvals.json`;
- `approvals list|add|remove|clear`;
- `--session-approval` and `--persist` validation, defaulting to session approval;
- config-enforced `allowedApps` and `deniedApps`;
- policy categories in config/model:
  - `external_send`,
  - `purchase`,
  - `destructive`,
  - `credential`,
  - `system_settings`.

Remaining:

- richer semantic detection of destructive/external app actions;
- audit log with no secret capture;
- interactive/non-interactive confirmation UX for policy categories.

### Phase 7 — install, packaging, signing: partially done

Delivered:

- `computer-use install --json` builds the helper with `scripts/build-helper-swiftc.sh` and copies it into a dev helper `.app` layout;
- helper path and helper binary env configuration;
- `doctor` checks helper availability, permissions, daemon socket state, app enumeration, macOS version, and writable screenshot dir.

Remaining:

- ad-hoc signing flow;
- release signing/notarization;
- stronger helper signature/bundle checks;
- packaging for Homebrew/npm/Cargo release workflows.

### Phase 8 — UX features: mostly done, optional features pending

Delivered:

- string batch mode;
- JSON stdin batch mode;
- default stop-on-failure batch behavior plus `--continue-on-error`;
- session management commands;
- bundled skills/instructions:
  - `core`,
  - `textedit`,
  - `calculator`.

Remaining:

- optional screenshot/control streaming;
- optional local dashboard.

## Current command status

Implemented helper-backed commands:

```text
apps
open
activate
wait
snapshot
screenshot
click / dblclick / rightclick
focus
fill / set-value
type / keyboard type
press / keydown / keyup
scroll / scrollintoview
drag
action / actions
get text / get value / get attr / get box
is enabled / is focused / is visible
mouse move / mouse down / mouse up / mouse click / mouse wheel
permissions status / permissions request / permissions open
approvals list / approvals add / approvals remove / approvals clear
session list / session current / session close
install
batch
skills list / skills get
config path / config show
doctor
```

Explicit optional future commands:

```text
stream *      -> not_implemented
dashboard *   -> not_implemented
```

## E2E and validation status

Default validation:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/build-helper-swiftc.sh
python3 scripts/metrics.py
scripts/quality.sh
```

Gated real E2E validation:

```bash
COMPUTER_USE_E2E=1 scripts/e2e.sh
```

Current E2E behavior:

- uses real helper and macOS APIs;
- skips permission-gated paths with a clear message when permissions are missing;
- opens TextEdit only for safe local workflows;
- closes apps started by tests;
- skips mutating TextEdit flow if TextEdit was already running to avoid touching user documents;
- does not require network;
- does not perform destructive/external actions.

## Next recommended work

1. Add stronger coordinate-space metadata for screenshots, windows, and displays.
2. Improve screenshot annotation styling/placement beyond the current basic overlays.
3. Add refetch/fingerprinting for stale element recovery.
4. Expand policy enforcement beyond app allow/deny and approval storage.
5. Add ad-hoc signing and then Developer ID signing/notarization.
6. Add richer app-specific skills/instructions.
7. Implement optional stream/dashboard only after core control remains stable.
