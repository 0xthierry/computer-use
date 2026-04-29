# Codex Mac Computer Use reverse-engineering notes

Date: 2026-04-29  
Host: macOS 26.4.1 arm64  
Codex app inspected: `/Applications/Codex.app`, version `26.422.71525`  
Computer Use plugin inspected: `computer-use@openai-bundled`, version `1.0.758`

This document summarizes the local reverse engineering performed against the installed Codex desktop app and its bundled **Mac Computer Use** plugin. The goal is not to clone proprietary OpenAI code, but to identify the architecture, OS APIs, command surface, safety model, and implementation patterns needed to build our own `computer-use` CLI for macOS, similar in spirit to `agent-browser`.

## Executive summary

Codex Mac Computer Use is implemented as a bundled Codex plugin that exposes an MCP server. The MCP server is a signed macOS helper application written in Swift/native code. It does not run as arbitrary JavaScript inside Electron.

High-level architecture:

```text
Codex Electron app
  -> bundled Codex app-server binary
    -> Codex plugin system
      -> computer-use MCP server: SkyComputerUseClient.app ... SkyComputerUseClient mcp
        -> local IPC to SkyComputerUseService.app
          -> macOS Accessibility API + ScreenCaptureKit + CGEvent/AppKit
```

## Current project implementation note

The local `computer-use` project now implements the recommended Rust CLI + Rust daemon + Swift helper direction described in these notes. It remains CLI/daemon-only and intentionally does not implement MCP. Current implementation details are maintained in `docs/architecture.md`, `docs/implementation-plan.md`, and `README.md`; this document remains a reverse-engineering/reference note for product and API patterns observed in Codex.

The key product pattern is:

1. Discover apps.
2. Require an app-specific approval.
3. Capture app/window state using screenshot + accessibility tree.
4. Return numbered element references.
5. Prefer accessibility element actions over raw coordinate input.
6. Fall back to synthetic mouse/keyboard events where needed.
7. Require the agent to re-query state before each action turn.

For our own CLI, the closest equivalent should be:

```text
computer-use open|app <app>
computer-use snapshot [-i] [--annotate]
computer-use click @e2
computer-use fill @e3 "text"
computer-use press "Command+L"
computer-use screenshot out.png
computer-use batch ...
computer-use close
```

## What was inspected

### Codex desktop bundle

Path:

```text
/Applications/Codex.app
```

Observed bundle metadata:

```text
CFBundleIdentifier: com.openai.codex
CFBundleShortVersionString: 26.422.71525
CFBundleExecutable: Codex
```

Important files:

```text
/Applications/Codex.app/Contents/MacOS/Codex
/Applications/Codex.app/Contents/Resources/app.asar
/Applications/Codex.app/Contents/Resources/codex
/Applications/Codex.app/Contents/Resources/codex_chronicle
/Applications/Codex.app/Contents/Resources/node
```

The desktop app is Electron-based. Its `app.asar` includes UI settings and plugin-management code. The actual computer-use implementation lives in the installed plugin cache, not primarily in the asar.

### Codex app entitlements

The Codex app has these relevant entitlements:

```text
com.apple.security.app-sandbox = false
com.apple.security.cs.allow-jit = true
com.apple.security.cs.allow-unsigned-executable-memory = true
com.apple.security.device.audio-input = true
com.apple.security.files.user-selected.read-write = true
com.apple.security.network.client = true
```

Notably, the main app is not sandboxed.

### Computer Use plugin installation

After enabling/installing Computer Use in Codex, the installed plugin appeared at:

```text
~/.codex/plugins/cache/openai-bundled/computer-use/1.0.758
```

The bundled marketplace source also exists at:

```text
~/.codex/.tmp/bundled-marketplaces/openai-bundled/plugins/computer-use
```

The enabled plugin entry is in:

```toml
# ~/.codex/config.toml
[plugins."computer-use@openai-bundled"]
enabled = true
```

### Plugin manifest

File:

```text
~/.codex/plugins/cache/openai-bundled/computer-use/1.0.758/.codex-plugin/plugin.json
```

Important fields:

```json
{
  "name": "computer-use",
  "version": "1.0.758",
  "description": "Control desktop apps on macOS from Codex through Computer Use.",
  "license": "Proprietary",
  "keywords": [
    "computer-use",
    "desktop-control",
    "macos",
    "automation",
    "accessibility"
  ],
  "mcpServers": "./.mcp.json",
  "interface": {
    "displayName": "Computer Use",
    "shortDescription": "Control Mac apps from Codex",
    "longDescription": "Mac Computer Use lets Codex use any app on your computer, including your web browsers and files you allow it to access. It may take screenshots or page content while working. You stay in control: you choose which apps to allow Codex to access, you can stop actions at any time, and control whether we use screenshots for training."
  }
}
```

### MCP server manifest

File:

```text
~/.codex/plugins/cache/openai-bundled/computer-use/1.0.758/.mcp.json
```

Content:

```json
{
  "mcpServers": {
    "computer-use": {
      "command": "./Codex Computer Use.app/Contents/SharedSupport/SkyComputerUseClient.app/Contents/MacOS/SkyComputerUseClient",
      "args": ["mcp"],
      "cwd": "."
    }
  }
}
```

This is a standard local MCP-server plugin shape: Codex starts the native binary with the `mcp` subcommand.

## Native app layout

Installed plugin layout:

```text
computer-use/1.0.758/
  .mcp.json
  .codex-plugin/plugin.json
  assets/app-icon.png
  Codex Computer Use.app/
    Contents/MacOS/SkyComputerUseService
    Contents/Info.plist
    Contents/Resources/Package_ComputerUse.bundle
    Contents/Resources/Package_ComputerUseClient.bundle
    Contents/Resources/Package_SlimCore.bundle
    Contents/SharedSupport/SkyComputerUseClient.app/
      Contents/MacOS/SkyComputerUseClient
      Contents/Info.plist
      Contents/Resources/SkyComputerUseClient_Parent.coderequirement
```

### Service app

Path:

```text
Codex Computer Use.app
```

Bundle metadata:

```text
CFBundleIdentifier: com.openai.sky.CUAService
CFBundleExecutable: SkyComputerUseService
CFBundleShortVersionString: 1.0
CFBundleVersion: 758
LSMinimumSystemVersion: 15.0
LSUIElement: true
```

`LSUIElement = true` means it runs as a background helper without a normal Dock icon/menu-bar app UI, though it can still show permission UI/status UI.

### MCP client app

Path:

```text
Codex Computer Use.app/Contents/SharedSupport/SkyComputerUseClient.app
```

Bundle metadata:

```text
CFBundleIdentifier: com.openai.sky.CUAService.cli
CFBundleExecutable: SkyComputerUseClient
CFBundleShortVersionString: 1.0
CFBundleVersion: 758
LSMinimumSystemVersion: 15.0
```

This is the binary referenced by `.mcp.json` and launched as:

```text
SkyComputerUseClient mcp
```

## Code-signing and launch constraints

Both service/client are signed by OpenAI:

```text
Authority: Developer ID Application: OpenAI OpCo, LLC (2DC432GLL2)
TeamIdentifier: 2DC432GLL2
Runtime: hardened runtime enabled
```

### Entitlements

Both service and client include:

```text
com.apple.application-identifier = 2DC432GLL2.com.openai.sky.CUAService[.cli]
com.apple.developer.team-identifier = 2DC432GLL2
com.apple.security.application-groups = ["2DC432GLL2.com.openai.sky.CUAService"]
com.apple.security.automation.apple-events = true
```

The application group is used for shared storage between the service/client.

### Parent launch constraint

The MCP client has a parent launch constraint:

```text
SkyComputerUseClient:
  Launch Constraints:
    Has Parent Launch Constraints
    reqs.team-identifier = 2DC432GLL2
```

Direct shell execution failed with:

```text
SIGKILL (Code Signature Invalid)
Launch Constraint Violation
```

This means the client is intentionally restricted so it can only be launched by a parent process signed by OpenAI's team. This prevents third-party reuse of the MCP client binary as a standalone tool.

The service app can be launched directly with `open`, but the service appears to validate IPC sender identity. Strings in the service include:

```text
cua_ipc_sender_responsible_team_id
cua_ipc_sender_responsible_signing_id
cua_ipc_sender_responsible_bundle_id
cua_ipc_sender_responsible_executable
```

Implication for our implementation: we should not attempt to reuse their binary. Build our own signed helper and CLI/daemon. Per project decision, our implementation must not expose an MCP mode.

## Runtime behavior observed

After enabling the plugin, launching the service app manually started:

```text
SkyComputerUseService
```

System logs showed:

```text
ScreenCaptureKit
ReplayKit captureScreenshot
TCC access checks for com.openai.sky.CUAService
```

Open files for the running service included:

```text
~/Library/Group Containers/2DC432GLL2.com.openai.sky.CUAService/Library/Application Support/Software/Analytics.db
~/Library/Caches/com.openai.sky.CUAService/Cache.db
~/Library/HTTPStorages/com.openai.sky.CUAService/httpstorages.sqlite
```

The group container observed:

```text
~/Library/Group Containers/2DC432GLL2.com.openai.sky.CUAService
```

It contained an analytics SQLite DB with tables:

```text
analytics_event
distinct_id
distinct_id_alias
```

No persistent app approval JSON was found during the brief runtime inspection, but binary strings mention `ComputerUseAppApprovals.json`, `persistentApprovals`, `sessionApprovedBundleIdentifiers`, and `approvedBundleIdentifiers`.

## Linked frameworks and OS APIs

Both service/client are Swift/native binaries. `otool -L` showed these relevant frameworks:

```text
AppKit.framework
ApplicationServices.framework
Carbon.framework
CoreGraphics.framework
CoreServices.framework
CryptoKit.framework
ImageIO.framework
Network.framework
OSLog.framework
QuartzCore.framework
ScreenCaptureKit.framework
ScriptingBridge.framework
Security.framework
SwiftUI.framework
WebKit.framework
```

The important implementation APIs inferred from linked frameworks and strings are below.

### Accessibility tree and actions

Relevant strings:

```text
AXUIElement
AXUIElementDestroyed
AXFocusedUIElementChanged
AXFocusedWindowChanged
AXMainWindowChanged
AXApplicationActivated
AXWindowMiniaturized
AXWindowDeminiaturized
AXScrollToVisible
AXScrollLeftByPage
AXScrollRightByPage
AXScrollUpByPage
AXScrollDownByPage
AXPress-like actions via accessibility action names
```

Internal component names:

```text
AccessibilitySupport.UIElementTree
AccessibilitySupport.UIElementTreeInvalidationMonitor
AccessibilitySupport.ApplicationWindow
AccessibilitySupport.SystemFocusedUIElementObserver
AccessibilitySupport.SystemFrontmostApplicationTracker
AccessibilitySupport.KeyWindowTracker
AccessibilitySupport.UIRecorder
```

This strongly indicates the main observation layer is based on Accessibility (`AXUIElement`) traversal:

- app AX root from PID;
- focused/key window resolution;
- recursive element traversal;
- element roles, labels, values, frames, actions;
- invalidation monitoring;
- action execution by AX action or AX attribute mutation.

### Screenshot capture

Relevant strings:

```text
ScreenCaptureKit
Capture Screenshot
Capture Screenshot File
Capture Accelerated Window Screenshot
Screenshot Implementation
The screen capture failed.
The screen capture size is invalid
skyshotImageFiles
screenshotURL
```

System logs confirmed ScreenCaptureKit/ReplayKit screenshot calls at runtime.

Likely flow:

1. Resolve target app window.
2. Capture target display/window or region.
3. Store screenshot in a temp/cache path.
4. Return screenshot URL/path to the MCP caller.
5. Pair screenshot pixels with accessibility frames.

### Synthetic input

Relevant strings:

```text
CGEventType
mouseEventWithType:location:modifierFlags:timestamp:windowNumber:context:eventNumber:clickCount:pressure:
clickEventTap
mouseDragged
SAIVirtualKeyPress
keyPressesForString
Unable to get current keyboard layout.
Unable to get keyboard layout data.
Unable to get keyboard layout pointer.
```

This indicates fallback/control input uses CoreGraphics events and keyboard-layout mapping.

Expected implementation choices:

- Prefer `AXUIElementPerformAction` for buttons/menu items.
- Prefer `AXUIElementSetAttributeValue` for fields/sliders when supported.
- Use `CGEvent` for coordinate clicks, drags, scroll wheels, and keyboard fallback.
- Handle keyboard-layout translation for printable text and shortcut keys.

### App discovery and focus

Relevant strings:

```text
NSRunningApplication
runningApplications
runningApplicationsWithBundleIdentifier:
URLForApplicationWithBundleIdentifier:
fullPathForApplication:
openApplicationAtURL:configuration:completionHandler:
frontmostApplication
kMDItemContentType == "com.apple.application-bundle" && kMDItemFSName == "*.app"
Index Application Directories
```

This implies:

- currently-running apps are discovered via `NSWorkspace.shared.runningApplications`;
- installed/recent apps are indexed with Spotlight/CoreSpotlight;
- app launches use LaunchServices/AppKit APIs;
- active/frontmost app is tracked.

### Apple Events / automation

Entitlement:

```text
com.apple.security.automation.apple-events = true
```

Linked framework:

```text
ScriptingBridge.framework
```

This may support app-specific automation or permission workflows. For our MVP, avoid Apple Events unless strictly needed, because it adds another TCC permission class.

## MCP tool surface inferred

Strings in `SkyComputerUseClient` reveal the MCP tools:

```text
list_apps
get_app_state
click
perform_secondary_action
scroll
drag
type_text
press_key
set_value
```

### Shared usage instructions exposed to the model

Observed instruction strings:

```text
Begin by calling `get_app_state` every turn you want to use Computer Use to get the latest state before acting. Codex will automatically stop the session after each assistant turn, so this step is required before interacting with apps in a new assistant turn.

The available tools are list_apps, get_app_state, click, perform_secondary_action, scroll, drag, type_text, press_key, and set_value. If any of these are not available in your environment, use tool_search to surface one before calling any Computer Use action tools.

Prefer element-targeted interactions over coordinate clicks when an index for the targeted element is available. Note that element indices are the sequential integers from the app state's accessibility tree.

Ask the user before taking destructive or externally visible actions such as sending, deleting, or purchasing.
```

### `list_apps`

Observed description:

```text
List the apps on this computer. Returns the set of apps that are currently running, as well as any that have been used in the last 14 days, including details on usage frequency
```

Likely output shape:

```json
{
  "apps": [
    {
      "name": "Safari",
      "bundleIdentifier": "com.apple.Safari",
      "path": "/Applications/Safari.app",
      "isRunning": true,
      "lastUsed": "...",
      "usageFrequency": "..."
    }
  ]
}
```

For our CLI, include at least:

```json
{
  "name": "Terminal",
  "bundleId": "com.apple.Terminal",
  "pid": 123,
  "path": "/System/Applications/Utilities/Terminal.app",
  "running": true,
  "frontmost": false
}
```

### `get_app_state`

Observed description:

```text
Start an app use session if needed, then get the state of the app's key window and return a screenshot and accessibility tree. This must be called once per assistant turn before interacting with the app
```

This is the central command. It likely:

1. resolves app name or bundle ID;
2. requests app approval if needed;
3. starts/activates the app if needed;
4. checks Accessibility and Screen Recording permissions;
5. captures screenshot;
6. builds accessibility tree;
7. assigns sequential element indices;
8. returns app/window metadata + screenshot path + AX tree.

Recommended output for our CLI:

```json
{
  "success": true,
  "app": {
    "name": "Calculator",
    "bundleId": "com.apple.calculator",
    "pid": 1234,
    "frontmost": true
  },
  "window": {
    "title": "Calculator",
    "frame": { "x": 100, "y": 80, "width": 400, "height": 600 }
  },
  "screenshot": {
    "path": "/tmp/computer-use/default/screenshot-....png",
    "width": 800,
    "height": 1200,
    "scale": 2
  },
  "refs": {
    "e1": { "role": "button", "name": "1", "frame": { "x": 10, "y": 10, "width": 40, "height": 40 }, "actions": ["press"] }
  },
  "tree": "- window \"Calculator\" [ref=e0]\n  - button \"1\" [ref=e1]\n"
}
```

### `click`

Observed parameter strings:

```text
Element index to click
X coordinate in screenshot pixel coordinates
Y coordinate in screenshot pixel coordinates
Number of clicks. Defaults to 1
Mouse button to click. Defaults to left.
Click an element by index or pixel coordinates from screenshot
Mouse action not supported for menu items
Failed to click menu item
feature/computerUseAlwaysSimulateClick
Prefer simulating physical clicks over Accessibilty actions.
```

Important design point: click supports both element-index and coordinate modes.

Expected behavior:

- If element ref/index exists and has a supported AX action, use AX action.
- If element cannot be AX-clicked, convert element center to screen coordinates and use CGEvent.
- If `--coordinate` is supplied, use raw screenshot pixel coordinates mapped to screen coordinates.
- Multi-click supports double/triple-click.

For our CLI:

```bash
computer-use click @e4
computer-use click 420 310
computer-use click @e4 --button right
computer-use click @e4 --count 2
```

### `perform_secondary_action`

Observed strings:

```text
perform_secondary_action
Secondary accessibility action name
Invoke a secondary accessibility action exposed by an element
```

This maps to accessibility actions other than default click/press, for example:

- show menu;
- increment/decrement;
- scroll to visible;
- app-specific AX actions.

For our CLI:

```bash
computer-use action @e7 "AXShowMenu"
computer-use action @e7 "AXIncrement"
computer-use actions @e7
```

### `set_value`

Observed description:

```text
Set the value of a settable accessibility element
```

Likely implementation:

```swift
AXUIElementSetAttributeValue(element, kAXValueAttribute as CFString, value as CFTypeRef)
```

For our CLI:

```bash
computer-use fill @e3 "hello@example.com"
computer-use set-value @e3 "hello@example.com"
```

Important: Not all controls support `AXValue`. For unsupported fields, fallback to focus + select-all + typing may be needed.

### `scroll`

Observed strings:

```text
Scroll direction: up, down, left, or right
Number of pages to scroll. Fractional values are supported. Defaults to 1
Scroll an element in a direction by a number of pages
AXScrollLeftByPage
AXScrollRightByPage
AXScrollUpByPage
AXScrollDownByPage
AXScrollToVisible
```

For our CLI:

```bash
computer-use scroll down
computer-use scroll down 2
computer-use scroll @e5 down 0.5
computer-use scrollintoview @e9
```

### `drag`

Observed strings:

```text
Start X coordinate
Start Y coordinate
End X coordinate
End Y coordinate
Drag from one point to another using pixel coordinates
mouseDragged
requiresUserDragAndDrop
```

Codex appears to use coordinate-based drag, not element-to-element drag.

For our CLI:

```bash
computer-use drag 100 200 500 600
computer-use drag @e2 @e8      # convenience: center-to-center
```

### `type_text`

Observed strings:

```text
Literal text to type
Type literal text using keyboard input
```

Likely types real keyboard events rather than AX value mutation. This matters for apps that require real input events.

For our CLI:

```bash
computer-use keyboard type "hello"
computer-use type @e3 "hello"
```

### `press_key`

Observed strings:

```text
Press a key or key-combination on the keyboard, including modifier and navigation keys.
  - This supports xdotool's `key` syntax.
```

For our CLI, support at least:

```bash
computer-use press Enter
computer-use press Tab
computer-use press Escape
computer-use press Command+L
computer-use press Command+A
computer-use press Shift+Return
computer-use press Control+Option+Left
```

Map these to macOS virtual keycodes and `CGEventFlags`.

## App-specific instructions

The plugin includes app-specific instruction Markdown files at:

```text
Codex Computer Use.app/Contents/Resources/Package_ComputerUseClient.bundle/Contents/Resources/AppInstructions/
```

Observed files:

```text
AppleMusic.md
Clock.md
iPhone Mirroring.md
Notion.md
Numbers.md
Spotify.md
```

These contain operational tips for specific apps, for example:

- Notion editing block behavior;
- Numbers cell editing quirks;
- Spotify search/playback state delays;
- Clock timer/alarm workflows;
- iPhone Mirroring keyboard shortcuts.

Design implication: our CLI should support a `skills` or `apps instructions` mechanism, like `agent-browser skills`, so agents can load app-specific guidance matching the installed CLI version.

Recommended commands:

```bash
computer-use apps instructions list
computer-use apps instructions get Notion
computer-use skills list
computer-use skills get core
```

## Chronicle is separate

Codex also ships:

```text
/Applications/Codex.app/Contents/Resources/codex_chronicle
```

This is not the active Computer Use control plane. It is a passive screen-memory/context feature. Strings show it:

- records privacy-filtered screen frames;
- uses ScreenCaptureKit;
- does OCR/summarization;
- writes recent-work memory summaries.

Do not model our active Computer Use CLI after Chronicle unless we also want passive memory/screen history. For the CLI we want direct, explicit, user-requested control.

## Important UX/safety properties to copy

### Require state before action

Codex enforces or strongly instructs:

```text
Call get_app_state every turn before actions.
```

This prevents stale refs and reduces mistakes.

For our CLI, implement:

- refs expire after action or after a timeout;
- actions fail with a helpful error if no current snapshot exists;
- `--force-stale-ref` exists only for debugging.

### Prefer refs over coordinates

Element refs are safer than coordinates because they carry role/name/frame/action context.

Recommended priority:

1. `@eN` ref with AX action.
2. `@eN` ref with center coordinate fallback.
3. explicit coordinates.
4. raw mouse operations.

### Approval gates

Codex stores per-app approvals and supports session vs persistent approval.

Recommended for our CLI:

```bash
computer-use approvals list
computer-use approvals add com.apple.TextEdit --session-approval
computer-use approvals add com.apple.TextEdit --persist
computer-use approvals remove com.apple.TextEdit
computer-use approvals clear
```

Policy options:

```bash
computer-use --allowed-apps com.apple.TextEdit,com.apple.Terminal snapshot
computer-use --deny-apps com.apple.mail click @e1
computer-use --confirm-actions click,type,press,drag
```

### Destructive/external action policy

Codex instructions tell the model to ask before sending/deleting/purchasing.

For our CLI, enforce with static policy categories:

- `external_send`: email, chat send, post, publish;
- `purchase`: buy/pay/subscribe;
- `destructive`: delete/remove/overwrite;
- `credential`: password manager, auth prompt, keychain;
- `system_settings`: privacy/security/settings changes.

The CLI cannot perfectly infer all categories, but can allow policy labels and app-specific rules.

## Proposed `computer-use` CLI design

The CLI should feel like `agent-browser`, but for native desktop apps.

### Installation

```bash
npm install -g computer-use
computer-use install        # installs/checks helper app and prompts permissions
computer-use doctor         # verifies AX, screen recording, helper signing, daemon state
```

Other install targets:

```bash
brew install computer-use
cargo install computer-use
```

### Core workflow

```bash
computer-use apps
computer-use open Calculator
computer-use snapshot -i --json
computer-use click @e4
computer-use press Enter
computer-use screenshot calc.png
computer-use close
```

### Command surface

Core commands:

```bash
computer-use apps                         # list running/recent/installed apps
computer-use open <app|bundle-id>         # launch/activate app and start session
computer-use activate <app|bundle-id>     # bring app to front
computer-use snapshot                     # accessibility tree with refs
computer-use snapshot -i                  # interactive elements only
computer-use snapshot --json              # machine-readable state
computer-use screenshot [path]            # capture current app/window/display
computer-use screenshot --annotate [path] # overlay refs on screenshot
computer-use click <ref|x y>
computer-use dblclick <ref|x y>
computer-use rightclick <ref|x y>
computer-use focus <ref>
computer-use fill <ref> <text>            # AX set-value, fallback to keyboard
computer-use set-value <ref> <value>      # strict AX set-value
computer-use type <ref> <text>            # focus then type text
computer-use keyboard type <text>         # type into current focus
computer-use press <key>                  # Enter, Tab, Command+A, etc.
computer-use keydown <key>
computer-use keyup <key>
computer-use scroll <dir> [amount]
computer-use scroll <ref> <dir> [amount]
computer-use scrollintoview <ref>
computer-use drag <x1> <y1> <x2> <y2>
computer-use drag <src-ref> <dst-ref>
computer-use action <ref> <action-name>   # secondary AX action
computer-use actions <ref>                # list AX actions for element
computer-use get text <ref>
computer-use get value <ref>
computer-use get attr <ref> <attr>
computer-use get box <ref>
computer-use is enabled <ref>
computer-use is focused <ref>
computer-use is visible <ref>
computer-use close                        # end session/daemon
computer-use close --all
```

Mouse commands:

```bash
computer-use mouse move <x> <y>
computer-use mouse down [button]
computer-use mouse up [button]
computer-use mouse click <x> <y>
computer-use mouse wheel <dy> [dx]
```

Batch:

```bash
computer-use batch \
  "open Calculator" \
  "snapshot -i" \
  "click @e4" \
  "press Enter"
```

JSON stdin batch:

```bash
echo '[
  ["open", "Calculator"],
  ["snapshot", "-i", "--json"],
  ["click", "@e4"]
]' | computer-use batch --json
```

Permissions and setup:

```bash
computer-use install
computer-use doctor
computer-use permissions status
computer-use permissions request accessibility
computer-use permissions request screen-recording
computer-use permissions open accessibility
computer-use permissions open screen-recording
```

Approvals:

```bash
computer-use approvals list
computer-use approvals add <bundle-id> --session-approval
computer-use approvals add <bundle-id> --persist
computer-use approvals remove <bundle-id>
computer-use approvals clear
```

Sessions:

```bash
computer-use --session agent1 open TextEdit
computer-use session list
computer-use session current
computer-use session close agent1
```

Streaming/dashboard, analogous to `agent-browser`:

```bash
computer-use stream enable [--port 4850]
computer-use stream status
computer-use stream disable
computer-use dashboard start
computer-use dashboard stop
```

### Selector/ref model

Use refs from the latest snapshot:

```text
@e1, @e2, @e3, ...
```

Example snapshot text:

```text
App: TextEdit (com.apple.TextEdit), pid=1234
Window: Untitled

- window "Untitled" [ref=e0] [x=100 y=80 w=700 h=500]
  - toolbar [ref=e1]
  - textArea "document" [ref=e2] [focused] [editable]
  - button "Share" [ref=e3] [actions=press]
```

JSON refs:

```json
{
  "e2": {
    "role": "textArea",
    "name": "document",
    "value": "Hello",
    "frame": { "x": 120, "y": 140, "width": 660, "height": 400 },
    "actions": ["focus", "setValue"],
    "editable": true,
    "enabled": true,
    "focused": true
  }
}
```

### Snapshot filtering options

Similar to `agent-browser`:

```bash
computer-use snapshot                    # full tree
computer-use snapshot -i                 # interactive/actionable only
computer-use snapshot -c                 # compact
computer-use snapshot -d 4               # max depth
computer-use snapshot --focused          # focused window/element branch
computer-use snapshot --app Safari       # specific app
computer-use snapshot --window "Title"   # specific window
computer-use snapshot --urls             # include detected URLs where available
computer-use snapshot --json
```

### Annotated screenshots

Codex returns screenshot URLs; our CLI should support annotation for multimodal models:

```bash
computer-use screenshot --annotate ./shot.png
```

Output:

```text
Screenshot saved to ./shot.png
[1] @e1 button "OK"
[2] @e2 textbox "Email"
[3] @e3 button "Submit"
```

The annotation layer should draw labels at AX frame centers or top-left corners. Use the same `@eN` refs as `snapshot`.

## Recommended implementation architecture

### Option A: Rust CLI + Swift helper app (recommended)

```text
Rust CLI
  -> local daemon / Unix socket
    -> Swift helper app (LSUIElement)
      -> Accessibility + ScreenCaptureKit + CGEvent
```

Pros:

- Rust gives a fast, portable CLI and daemon similar to `agent-browser`.
- Swift helper makes macOS API usage much easier and safer.
- Helper can be signed and granted TCC permissions as a stable bundle ID.
- CLI can be distributed via npm/Homebrew/Cargo, with helper installed on first run.

Cons:

- Multi-language build/release pipeline.
- Need code signing/notarization for best UX.

### Option B: all-Swift CLI/helper

Pros:

- Simple macOS API usage.
- One language for platform code.

Cons:

- Less portable packaging.
- Harder to match `agent-browser` Rust daemon style.

### Option C: all-Rust with Objective-C bindings

Pros:

- Single Rust binary.

Cons:

- ScreenCaptureKit and Accessibility from Rust are painful.
- TCC permission identity is less friendly unless packaged as `.app`.
- More unsafe FFI.

Recommendation: **Rust CLI/daemon + signed Swift LSUIElement helper**.

## Proposed process model

```text
computer-use CLI command
  -> reads config/session
  -> starts daemon if needed
  -> daemon ensures helper app is running
  -> daemon sends request to helper over Unix socket or XPC
  -> helper performs macOS operation
  -> daemon caches refs/screenshot/session state
  -> CLI prints human or JSON output
```

### IPC between daemon and helper

Use one of:

1. Unix domain socket with newline-delimited JSON-RPC.
2. XPC service.
3. Localhost HTTP server bound to `127.0.0.1`.

Recommendation for MVP: Unix domain socket or stdio child process during development; XPC later.

Message example:

```json
{"id":1,"method":"snapshot","params":{"app":"com.apple.TextEdit","interactive":true}}
```

Response:

```json
{"id":1,"result":{"app":{...},"tree":"...","refs":{...},"screenshot":{...}}}
```

### Helper identity and TCC

TCC permissions attach to a bundle identifier and code signature. A stable helper app is important:

```text
com.yourcompany.ComputerUse.Helper
```

The helper should be installed at a stable path, for example:

```text
~/Library/Application Support/computer-use/Computer Use Helper.app
```

or globally:

```text
/Applications/Computer Use Helper.app
```

User-facing permission prompts should name the helper clearly.

## macOS implementation details

### Accessibility permission

Check:

```swift
AXIsProcessTrusted()
```

Prompt:

```swift
AXIsProcessTrustedWithOptions([
  kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true
] as CFDictionary)
```

Open Settings:

```text
x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility
```

### Screen Recording permission

Check/request:

```swift
CGPreflightScreenCaptureAccess()
CGRequestScreenCaptureAccess()
```

Open Settings:

```text
x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture
```

### App lookup

Running apps:

```swift
NSWorkspace.shared.runningApplications
```

Launch app:

```swift
NSWorkspace.shared.openApplication(at:configuration:completionHandler:)
```

Bundle lookup:

```swift
NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleID)
```

### Accessibility tree traversal

Start from app root:

```swift
let app = AXUIElementCreateApplication(pid)
```

Common attributes:

```text
AXRole
AXSubrole
AXTitle
AXDescription
AXValue
AXPlaceholderValue
AXEnabled
AXFocused
AXFrame / AXPosition + AXSize
AXChildren
AXVisibleChildren
AXSelectedChildren
AXFocusedUIElement
AXWindows
AXMainWindow
AXFocusedWindow
AXActions
```

Pseudo-code:

```swift
func buildTree(element: AXUIElement, depth: Int) -> Node {
  let role = copyString(element, kAXRoleAttribute)
  let title = copyString(element, kAXTitleAttribute)
  let value = copyValue(element, kAXValueAttribute)
  let frame = copyFrame(element)
  let actions = copyActionNames(element)
  let children = copyChildren(element).map { buildTree($0, depth + 1) }
  return Node(role, title, value, frame, actions, children)
}
```

Need guardrails:

- max depth;
- max children per node;
- cycle detection / element identity cache;
- timeout per snapshot;
- skip huge hidden subtrees by default;
- compact mode to remove empty structural elements.

### Ref assignment

Refs should be stable within one snapshot:

```text
e0 = root window
e1..eN = visible/actionable nodes in traversal order
```

Cache map:

```rust
HashMap<Ref, ElementLocator>
```

Do **not** store raw `AXUIElement` across long periods without validation. Codex has a `RefetchableSkyshotAXTree` and strings for invalidated element recovery:

```text
The element ID is no longer valid. Try to get the on-screen content again...
```

For our MVP:

- expire refs after 30 seconds or after each mutating action;
- require `snapshot` again when stale;
- later implement refetch by accessibility path/fingerprint.

### Element fingerprinting for refetch

A useful locator path:

```json
{
  "bundleId": "com.apple.TextEdit",
  "pid": 1234,
  "windowTitle": "Untitled",
  "path": [0, 3, 2],
  "role": "AXButton",
  "title": "Save",
  "frame": { "x": 100, "y": 200, "w": 80, "h": 24 }
}
```

If the raw element is invalid:

1. rebuild tree;
2. try exact path;
3. verify role/title/frame similarity;
4. if ambiguous, fail and ask user/agent to snapshot again.

### Screenshot capture

Use ScreenCaptureKit on modern macOS:

- enumerate `SCShareableContent`;
- select display/window;
- capture image;
- save PNG/JPEG.

Coordinate handling is critical:

- Accessibility frames use global screen coordinates in points.
- Screenshots may be pixels.
- Retina scale means `pixel = point * scale`.
- Multiple displays can have negative origins.
- App windows may be partially offscreen.

Our JSON should always include:

```json
{
  "coordinateSpace": "global-screen-points",
  "screenshotCoordinateSpace": "image-pixels",
  "scale": 2.0,
  "display": { "id": 1, "framePoints": { ... } },
  "windowFramePoints": { ... },
  "imageSizePixels": { ... }
}
```

### Click implementation

Ref click algorithm:

1. Load latest ref.
2. If action list includes `AXPress`, call `AXUIElementPerformAction(element, kAXPressAction)`.
3. If menu item has menu-specific behavior, handle AX menu action.
4. Otherwise compute center point and synthesize mouse events.
5. After action, invalidate snapshot/ref cache.

Coordinate click algorithm:

1. Convert screenshot pixel coordinate to global point.
2. Move/click using `CGEvent`.
3. Invalidate snapshot/ref cache.

Synthetic click pseudo-code:

```swift
let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown, mouseCursorPosition: point, mouseButton: .left)
let up = CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp, mouseCursorPosition: point, mouseButton: .left)
down?.post(tap: .cghidEventTap)
up?.post(tap: .cghidEventTap)
```

### Keyboard implementation

Shortcut keys:

- Map key names to virtual keycodes.
- Apply `CGEventFlags` for command/shift/option/control.

Text input options:

1. Unicode `CGEventKeyboardSetUnicodeString` for text.
2. Pasteboard + Cmd+V for large text, if policy permits clipboard use.
3. App-specific AX set-value for fields.

Recommended CLI distinction:

```bash
computer-use fill @e1 "text"        # semantic value-setting
computer-use keyboard type "text"   # actual typing events
computer-use clipboard paste         # explicit clipboard use
```

### Scroll implementation

Priority:

1. AX scroll actions, e.g. `AXScrollDownByPage`.
2. Scroll bar/value manipulation.
3. CGEvent scroll wheel fallback at element center.

### Drag implementation

Use CGEvent mouse down, multiple move steps, mouse up.

Need configurable duration/steps:

```bash
computer-use drag 100 100 500 500 --duration 700ms --steps 30
```

## Configuration proposal

Config locations, similar to `agent-browser`:

1. `~/.computer-use/config.json`
2. `./computer-use.json`
3. `COMPUTER_USE_*` env vars
4. CLI flags

Example:

```json
{
  "screenshotDir": "./computer-shots",
  "annotate": true,
  "maxOutput": 50000,
  "allowedApps": ["com.apple.TextEdit", "com.apple.calculator"],
  "confirmActions": ["external_send", "purchase", "destructive"],
  "defaultTimeout": 25000,
  "idleTimeoutMs": 300000
}
```

Environment variables:

```text
COMPUTER_USE_SESSION
COMPUTER_USE_SCREENSHOT_DIR
COMPUTER_USE_ANNOTATE
COMPUTER_USE_MAX_OUTPUT
COMPUTER_USE_ALLOWED_APPS
COMPUTER_USE_DENIED_APPS
COMPUTER_USE_ACTION_POLICY
COMPUTER_USE_CONFIRM_ACTIONS
COMPUTER_USE_CONFIRM_INTERACTIVE
COMPUTER_USE_DEFAULT_TIMEOUT
COMPUTER_USE_IDLE_TIMEOUT_MS
COMPUTER_USE_HELPER_PATH
COMPUTER_USE_DAEMON_SOCKET
```

## Agent-mode output and content safety

Like `agent-browser`, support `--json` everywhere.

Standard response:

```json
{
  "success": true,
  "data": {},
  "warnings": [],
  "durationMs": 42
}
```

Error response:

```json
{
  "success": false,
  "error": {
    "code": "permission_denied",
    "message": "Accessibility permission is not granted for Computer Use Helper.",
    "recovery": "Run `computer-use permissions open accessibility` and enable the helper."
  }
}
```

Content boundary support:

```bash
computer-use --content-boundaries snapshot
```

This should wrap app-visible text in delimiters so agents can distinguish observed UI content from instructions.

## Doctor command requirements

`computer-use doctor` should check:

- macOS version;
- helper installed;
- helper code signature valid;
- helper bundle ID stable;
- Accessibility permission status;
- Screen Recording permission status;
- ability to enumerate apps;
- ability to snapshot a harmless app/window;
- daemon socket/pid state;
- stale socket cleanup;
- screenshot output path writable;
- config validity.

Example:

```text
Computer Use Doctor
===================
Helper app: OK (/Applications/Computer Use Helper.app)
Code signature: OK
Accessibility: GRANTED
Screen Recording: GRANTED
App enumeration: OK (37 apps)
Screenshot test: OK
Daemon: running pid 12345
```

## Implementation roadmap

### Phase 1: local Swift proof of concept

Build a Swift command-line prototype that can:

- list running apps;
- resolve app by name/bundle ID;
- check Accessibility permission;
- print AX tree for frontmost app;
- click an AX button by index.

No daemon yet.

### Phase 2: screenshot + refs

Add:

- Screen Recording permission check;
- screenshot capture;
- ref assignment;
- JSON output;
- coordinate transform;
- annotated screenshot.

### Phase 3: Rust CLI + daemon

Add:

- `computer-use` Rust CLI;
- persistent daemon;
- session state;
- `snapshot`, `click`, `fill`, `press`, `screenshot`;
- `batch` command.

### Phase 4: signed helper app

Add:

- stable `.app` helper bundle;
- install command;
- permission setup UI or command helpers;
- code signing/notarization pipeline.

### Phase 5: safety and policy

Add:

- app approvals;
- allowed/denied app config;
- action confirmation;
- content boundaries;
- output truncation;
- audit log.

### Phase 6: dashboard/streaming

Add:

- live screenshot stream;
- command activity feed;
- click/keyboard passthrough;
- dashboard similar to agent-browser.

### Phase 7: packaging and install hardening

Add:

- `computer-use install` helper placement/update flow;
- ad-hoc signing for dev builds;
- later Developer ID signing and notarization;
- release validation for the Cargo package and Swift helper bundle.

Do not add an MCP server mode; the project decision is explicitly CLI/daemon only.

## Initial API spec excerpt

### `computer-use apps --json`

```json
{
  "success": true,
  "data": {
    "apps": [
      {
        "name": "TextEdit",
        "bundleId": "com.apple.TextEdit",
        "pid": 1234,
        "running": true,
        "frontmost": false,
        "path": "/System/Applications/TextEdit.app"
      }
    ]
  }
}
```

### `computer-use snapshot --json`

```json
{
  "success": true,
  "data": {
    "session": "default",
    "snapshotId": "snap_abc123",
    "app": {
      "name": "TextEdit",
      "bundleId": "com.apple.TextEdit",
      "pid": 1234
    },
    "window": {
      "title": "Untitled",
      "frame": { "x": 100, "y": 80, "width": 800, "height": 600 }
    },
    "screenshot": {
      "path": "/tmp/computer-use/default/snap_abc123.png",
      "width": 1600,
      "height": 1200,
      "scale": 2
    },
    "tree": "- window \"Untitled\" [ref=e0]\n  - textArea [ref=e1]\n",
    "refs": {
      "e1": {
        "role": "textArea",
        "name": "",
        "value": "",
        "frame": { "x": 120, "y": 140, "width": 760, "height": 520 },
        "actions": ["focus", "setValue"],
        "enabled": true,
        "focused": false,
        "editable": true
      }
    }
  }
}
```

### `computer-use click @e1 --json`

```json
{
  "success": true,
  "data": {
    "action": "click",
    "target": "@e1",
    "method": "accessibility-action",
    "invalidatedSnapshot": "snap_abc123"
  }
}
```

### Stale ref error

```json
{
  "success": false,
  "error": {
    "code": "stale_ref",
    "message": "Ref @e1 belongs to an old snapshot. Run `computer-use snapshot` again."
  }
}
```

## Evidence commands used

Representative local commands used during inspection:

```bash
/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' /Applications/Codex.app/Contents/Info.plist
codesign -d --entitlements :- /Applications/Codex.app
find ~/.codex/plugins/cache/openai-bundled/computer-use -maxdepth 8 -type f
python3 -m json.tool ~/.codex/plugins/cache/openai-bundled/computer-use/1.0.758/.mcp.json
codesign -dvvvv ".../SkyComputerUseClient.app"
codesign -d --entitlements :- ".../Codex Computer Use.app"
otool -L ".../SkyComputerUseService"
otool -L ".../SkyComputerUseClient"
strings -a -n 8 ".../SkyComputerUseClient" | grep -Eai 'list_apps|get_app_state|click|scroll|drag|type_text|press_key|set_value'
log show --last 2m --predicate 'process CONTAINS "SkyComputerUse" OR eventMessage CONTAINS[c] "CUAService"'
lsof -p <SkyComputerUseService pid>
```

Ghidra CLI was attempted but not usable in the current environment because it is not configured:

```text
Ghidra installation not found. Set GHIDRA_INSTALL_DIR or run 'ghidra init'
```

The reverse engineering here is therefore based on bundle inspection, manifests, code signatures, entitlements, linked frameworks, strings, process/runtime logs, and filesystem observations.

## Key takeaways for our build

1. Build an explicit native macOS helper; do not rely on browser automation primitives.
2. Use Accessibility tree + screenshot as the core observation model.
3. Use stable refs (`@e1`) from snapshots, not raw coordinates by default.
4. Prefer AX actions/set-value over synthetic input; fallback to CGEvent.
5. Require fresh snapshots before actions.
6. Treat Screen Recording and Accessibility as first-class setup/doctor concerns.
7. Include app approvals and action policy from day one.
8. Keep the public integration surface as CLI/daemon only; do not add MCP.
9. Match `agent-browser` ergonomics: fast daemon, JSON mode, batch, screenshots, refs, sessions, doctor, skills.
10. Keep app-specific instruction files bundled and versioned with the CLI.
