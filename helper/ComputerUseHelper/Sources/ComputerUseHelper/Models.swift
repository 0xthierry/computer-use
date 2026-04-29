import Foundation

struct StandardResponse<T: Encodable>: Encodable {
    let success: Bool
    let data: T?
    let error: ErrorBody?
}

struct ErrorBody: Codable, Error {
    let code: String
    let message: String
    let recovery: String?
    let suggestions: [AppSuggestion]?

    init(code: String, message: String, recovery: String? = nil, suggestions: [AppSuggestion]? = nil) {
        self.code = code
        self.message = message
        self.recovery = recovery
        self.suggestions = suggestions
    }
}

struct EmptyData: Encodable {}

struct PermissionStatus: Codable {
    let accessibilityTrusted: Bool
    let screenCapturePreflight: Bool
}

struct AppSuggestion: Codable {
    let name: String
    let bundleId: String
    let path: String?
    let running: Bool
}

struct AppInfo: Codable {
    let name: String
    let bundleId: String
    let pid: Int32?
    let running: Bool
    let frontmost: Bool
    let path: String?
}

struct AppsData: Codable { let apps: [AppInfo] }
struct AppData: Codable { let app: AppInfo }

struct Point: Codable { let x: Double; let y: Double }

struct Frame: Codable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double

    var center: Point { Point(x: x + width / 2.0, y: y + height / 2.0) }
}

struct WindowInfo: Codable { let title: String; let frame: Frame }

struct ElementLocator: Codable {
    let pid: Int32
    let path: [Int]
    let role: String?
    let name: String?
    let frame: Frame?
}

struct ElementInfo: Codable {
    let role: String
    let name: String?
    let value: String?
    let frame: Frame?
    let actions: [String]
    let enabled: Bool?
    let focused: Bool?
    let editable: Bool?
    let locator: ElementLocator?
}

struct ScreenshotInfo: Codable {
    let path: String
    let width: UInt32
    let height: UInt32
    let scale: Double
    let annotated: Bool
    let annotationCount: Int
}

struct ScreenshotAnnotation: Codable {
    let refId: String
    let label: String
    let frame: Frame
}

struct Snapshot: Codable {
    let session: String
    let snapshotId: String
    let app: AppInfo
    let window: WindowInfo?
    let screenshot: ScreenshotInfo?
    let tree: String
    let refs: [String: ElementInfo]
}

struct TargetSpec: Codable {
    let refId: String?
    let locator: ElementLocator?
    let point: Point?
    let frame: Frame?
}

struct ActionResult: Codable {
    let action: String
    let target: String?
    let method: String
}

struct ActionsData: Codable { let actions: [String] }
struct BoolData: Codable { let value: Bool }
struct StringData: Codable { let value: String? }
struct BoxData: Codable { let value: Frame? }
