# computer-use architecture

`computer-use` is a Cargo-distributed macOS automation CLI. It intentionally does **not** expose or implement MCP.

## Current stack

```text
computer-use Rust CLI
  -> Rust Unix-domain-socket daemon/session manager
    -> Swift native helper process over JSON stdin/stdout
      -> NSWorkspace + AXUIElement + ScreenCaptureKit + CGEvent/AppKit
```

The CLI is the public interface. The daemon is an implementation detail that is started on demand and exits after an idle timeout. The Swift helper owns all direct macOS API calls. The daemon owns state that should survive across individual CLI invocations.

## Workspace layout

```text
Cargo.toml
crates/
  computer-use-cli/      # package `computer-use`, binary `computer-use`
  computer-use-core/     # shared config, protocol, policy, output, doctor types
helper/
  ComputerUseHelper/     # Swift helper source and helper app Info.plist
scripts/
  build-helper-swiftc.sh # direct swiftc helper build, used while SwiftPM is blocked
  quality.sh             # full local quality gate
docs/
  architecture.md
  implementation-plan.md
  quality.md
  swiftpm-blocker.md
```

## Process model

```text
computer-use <command>
  -> parse config/env/global args
  -> connect to daemon socket or start `computer-use __daemon`
  -> send daemon JSON request over Unix domain socket
  -> daemon validates session/ref/policy state
  -> daemon invokes Swift helper with one JSON request on stdin
  -> helper performs macOS API operation and returns JSON
  -> daemon updates sessions/refs/screenshots/approvals
  -> CLI prints standard human or JSON output
```

The helper currently runs as a short-lived process per daemon request. This keeps the development implementation simple and gives TCC a stable helper binary/app identity. A persistent helper service or XPC transport can be introduced later without changing the public CLI.

## Rust CLI modules

```text
crates/computer-use-cli/src/
  main.rs                 # small entrypoint
  cli.rs                  # module exports
  cli/schema.rs           # clap command schema
  cli/args.rs             # typed argument validation/parsing
  cli/dispatch.rs         # command -> daemon request mapping
  cli/handlers.rs         # top-level command handlers
  cli/output.rs           # standard JSON/human output
  cli/batch.rs            # string and JSON-stdin batch mode
  cli/install.rs          # dev helper install
  cli/skills.rs           # bundled skill/instruction lookup
  cli/daemon/
    client.rs             # on-demand daemon connection/start
    server.rs             # Unix socket server loop
    state.rs              # sessions/current app/snapshot cache
    actions.rs            # ref resolution and action dispatch
    approvals.rs          # session and persistent approvals
    helper.rs             # helper process invocation
    util.rs               # daemon error helpers
```

## Core crate modules

```text
crates/computer-use-core/src/
  config.rs               # config defaults, overlays, env vars, helper paths
  doctor.rs               # runtime/environment checks
  output.rs               # StandardResponse and error envelopes
  policy.rs               # policy enums and shared input enums
  protocol/
    daemon.rs             # CLI/daemon JSON protocol types
    helper.rs             # daemon/helper JSON protocol types
    models.rs             # apps, windows, refs, snapshots, screenshots
    actions.rs            # shared action/query enums
```

## Swift helper modules

```text
helper/ComputerUseHelper/Sources/ComputerUseHelper/
  main.swift              # direct CLI and JSON stdin entrypoint
  Dispatch.swift          # helper request dispatch
  Models.swift            # response/domain models
  RequestModels.swift     # request decoding
  Apps.swift              # NSWorkspace app list/open/activate
  Permissions.swift       # Accessibility and Screen Recording probes/requests
  Snapshot.swift          # bounded AX tree traversal and ref assignment
  Accessibility.swift     # AX app/window/element lookup
  AXBasic.swift           # AX scalar/array/action helpers
  AXGeometry.swift        # AX frame/point/size helpers
  Screenshot.swift        # ScreenCaptureKit screenshots
  ElementActions.swift    # AX click/focus/value/scroll/action
  InputActions.swift      # type/press/drag high-level actions
  MouseActions.swift      # raw mouse and scroll-wheel helpers
  CGPost.swift            # low-level CGEvent posting
  Keyboard.swift          # key-combo parsing and virtual key codes
  QueryActions.swift      # get/is helpers
```

## State ownership

Daemon-owned state:

- sessions;
- current target app per session;
- latest snapshot id and ref map per session;
- ref expiry;
- screenshot output paths;
- session approvals;
- persistent approvals under `~/.computer-use/approvals.json`;
- allowed/denied app policy enforcement.

Helper-owned behavior:

- app discovery/open/activation via `NSWorkspace`;
- permission status/request via Accessibility/CoreGraphics APIs;
- AX traversal and element location;
- AX actions and value mutation;
- ScreenCaptureKit screenshot capture;
- CGEvent mouse/keyboard fallback;
- pasteboard-based text fallback when AX/CGEvent typing is not reliable.

## Public output contract

All command JSON output uses the standard envelope:

```json
{
  "success": true,
  "data": {},
  "duration_ms": 12
}
```

Runtime failures use a JSON error envelope on stderr when `--json` is set:

```json
{
  "success": false,
  "error": {
    "code": "stale_ref",
    "message": "ref is missing or expired; run `computer-use snapshot` again"
  },
  "duration_ms": 3
}
```

## Generic app resolution and waits

`open`, `activate`, and app waits use generic app matching for coding-agent workflows. App targets may be exact app names, case-insensitive names, unambiguous partial names, explicit bundle ids (`--bundle-id`), or explicit `.app` paths (`--path`). The Swift helper reports regular installed/running apps, while the Rust daemon applies deterministic matching and returns machine-actionable `ambiguous_app` or `app_not_found` errors with suggestions when a target cannot be resolved.

`wait` is intentionally generic: it supports `--seconds`, `--app ... --frontmost`, and `--app ... --running` with `--timeout-ms`. Timeouts return `timeout` errors with recovery guidance instead of sleeping indefinitely.

`batch` stops on first failure by default and preserves each child command's structured `success`, `data`, or `error` in the result array. `--continue-on-error` runs all children.

## Snapshot/ref model

`snapshot` returns:

- app metadata;
- window metadata when available;
- screenshot metadata when capture succeeds;
- a text tree;
- a map of refs keyed as `eN`.

External commands use refs as `@eN`; daemon internals normalize to `eN`. Refs expire after `ref_expiry_ms` and are invalidated by mutating actions. Mutating action responses include `invalidatedSnapshot` when a cached snapshot was invalidated. `screenshot --annotate` uses the latest fresh snapshot's ref frames to draw basic boxes and labels; it returns `stale_ref` when no fresh framed refs are available.

## Safety model

Current safety behavior:

- macOS 15+ only;
- no network dependency;
- no MCP transport or server;
- prefer refs and AX actions/value mutation over raw coordinates;
- allowed/denied app config enforced by daemon;
- session and persistent app approvals;
- standard policy categories present in the command/config model:
  - `external_send`,
  - `purchase`,
  - `destructive`,
  - `credential`,
  - `system_settings`.

The CLI cannot infer every destructive/external action from arbitrary UI content yet. Future work should add richer app-specific policy gates and audit logging.

## Doctor checks

`computer-use doctor --json` currently checks:

- macOS version;
- screenshot directory writability;
- helper executable availability;
- Accessibility permission status;
- Screen Recording permission status;
- daemon socket state and stale socket detection;
- helper app enumeration smoke.

## Current limitations

- Helper is development/unsigned; release signing and notarization are future work.
- Helper packaging is a simple dev app bundle copied by `computer-use install`.
- SwiftPM validation is blocked on this host; use `scripts/build-helper-swiftc.sh` until the host CLT issue is fixed.
- `stream` and `dashboard` are optional future features and intentionally return clean `not_implemented` errors.
- Screenshot annotations are basic ref/frame boxes and labels from the latest fresh snapshot; richer multi-display coordinate metadata remains future work.
