import AppKit
import Foundation

func dispatch(_ request: HelperRequest) throws {
    let params = request.params ?? .empty
    switch request.method {
    case "status": success(permissionStatus(prompt: params.prompt ?? false))
    case "request_permission": success(requestPermission(params.permission ?? ""))
    case "list_apps": success(AppsData(apps: listApps()))
    case "open": success(AppData(app: try openApp(appTarget(params))))
    case "activate": success(AppData(app: try activateApp(appTarget(params))))
    case "snapshot": success(try snapshot(options: snapshotOptions(params)))
    case "screenshot": success(try captureScreenshot(path: params.path, annotate: params.annotate ?? false, app: try optionalApp(params.app), annotations: params.annotations ?? []))
    case "click": try dispatchClick(params)
    case "focus": success(try focus(target: required(params.target, "target")))
    case "set_value": try dispatchSetValue(params)
    case "type_text": success(try typeText(target: params.target, text: required(params.text, "text")))
    case "press_key": try dispatchPress(params)
    case "scroll": try dispatchScroll(params)
    case "scroll_into_view": success(try scrollIntoView(target: required(params.target, "target")))
    case "drag": try dispatchDrag(params)
    case "action": try dispatchAction(params)
    case "actions": success(ActionsData(actions: try availableActions(target: required(params.target, "target"))))
    case "get": try dispatchGet(params)
    case "is": try dispatchIs(params)
    case "mouse": success(try mouse(action: required(params.mouseAction, "action")))
    default: failure(ErrorBody(code: "unknown_command", message: "Unknown helper command: \(request.method)"), exitCode: 64)
    }
}

func snapshotOptions(_ params: RequestParams) -> SnapshotOptions {
    SnapshotOptions(
        app: params.app,
        interactive: params.interactive ?? false,
        compact: params.compact ?? false,
        depth: params.depth ?? 8,
        focused: params.focused ?? false,
        window: params.window,
        session: params.session ?? "default",
        screenshotPath: params.screenshotPath
    )
}

func optionalApp(_ app: String?) throws -> NSRunningApplication? {
    guard let app else { return nil }
    return try frontmostOrNamedApp(app)
}

func appTarget(_ params: RequestParams) -> AppTarget {
    AppTarget(name: params.app, bundleId: params.bundleId, path: params.appPath)
}

func required<T>(_ value: T?, _ name: String) throws -> T {
    guard let value else {
        throw ErrorBody(code: "invalid_arguments", message: "Missing required field: \(name)")
    }
    return value
}

private func dispatchClick(_ p: RequestParams) throws {
    success(try click(target: required(p.target, "target"), button: p.button ?? "left", count: p.count ?? 1))
}

private func dispatchSetValue(_ p: RequestParams) throws {
    success(try setValue(target: required(p.target, "target"), value: required(p.value, "value")))
}

private func dispatchPress(_ p: RequestParams) throws {
    success(try pressKey(key: required(p.key, "key"), phase: p.phase ?? "press"))
}

private func dispatchScroll(_ p: RequestParams) throws {
    success(try scroll(target: p.target, direction: p.direction ?? "down", amount: p.amount ?? 1.0))
}

private func dispatchDrag(_ p: RequestParams) throws {
    success(try drag(start: required(p.start, "start"), end: required(p.end, "end"), durationMs: p.durationMs, steps: p.steps))
}

private func dispatchAction(_ p: RequestParams) throws {
    success(try performAction(target: required(p.target, "target"), action: required(p.actionName, "action")))
}

private func dispatchGet(_ p: RequestParams) throws {
    success(try getAttribute(target: required(p.target, "target"), attr: required(p.attr, "attr")))
}

private func dispatchIs(_ p: RequestParams) throws {
    success(BoolData(value: try isState(target: required(p.target, "target"), state: p.state ?? "visible")))
}
