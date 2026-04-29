import Foundation

struct HelperRequest: Decodable {
    let method: String
    let params: RequestParams?
}

struct RequestParams: Decodable {
    let prompt: Bool?
    let permission: String?
    let app: String?
    let bundleId: String?
    let appPath: String?
    let interactive: Bool?
    let compact: Bool?
    let depth: Int?
    let focused: Bool?
    let window: String?
    let urls: Bool?
    let contentBoundaries: Bool?
    let session: String?
    let screenshotPath: String?
    let path: String?
    let annotate: Bool?
    let annotations: [ScreenshotAnnotation]?
    let target: TargetSpec?
    let start: TargetSpec?
    let end: TargetSpec?
    let button: String?
    let count: UInt8?
    let value: String?
    let text: String?
    let key: String?
    let phase: String?
    let direction: String?
    let amount: Double?
    let durationMs: UInt64?
    let steps: UInt16?
    let actionName: String?
    let mouseAction: MouseRequest?
    let attr: AttributeRequest?
    let state: String?

    static let empty = RequestParams()

    init() {
        prompt = nil; permission = nil; app = nil; bundleId = nil; appPath = nil; interactive = nil; compact = nil; depth = nil
        focused = nil; window = nil; urls = nil; contentBoundaries = nil; session = nil
        screenshotPath = nil; path = nil; annotate = nil; annotations = nil; target = nil; start = nil; end = nil
        button = nil; count = nil; value = nil; text = nil; key = nil; phase = nil
        direction = nil; amount = nil; durationMs = nil; steps = nil; actionName = nil
        mouseAction = nil; attr = nil; state = nil
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        prompt = try c.decodeIfPresent(Bool.self, forKey: .prompt)
        permission = try c.decodeIfPresent(String.self, forKey: .permission)
        app = try c.decodeIfPresent(String.self, forKey: .app)
        bundleId = try c.decodeIfPresent(String.self, forKey: .bundleId)
        appPath = try c.decodeIfPresent(String.self, forKey: .appPath)
        interactive = try c.decodeIfPresent(Bool.self, forKey: .interactive)
        compact = try c.decodeIfPresent(Bool.self, forKey: .compact)
        depth = try c.decodeIfPresent(Int.self, forKey: .depth)
        focused = try c.decodeIfPresent(Bool.self, forKey: .focused)
        window = try c.decodeIfPresent(String.self, forKey: .window)
        urls = try c.decodeIfPresent(Bool.self, forKey: .urls)
        contentBoundaries = try c.decodeIfPresent(Bool.self, forKey: .contentBoundaries)
        session = try c.decodeIfPresent(String.self, forKey: .session)
        screenshotPath = try c.decodeIfPresent(String.self, forKey: .screenshotPath)
        path = try c.decodeIfPresent(String.self, forKey: .path)
        annotate = try c.decodeIfPresent(Bool.self, forKey: .annotate)
        annotations = try c.decodeIfPresent([ScreenshotAnnotation].self, forKey: .annotations)
        target = try c.decodeIfPresent(TargetSpec.self, forKey: .target)
        start = try c.decodeIfPresent(TargetSpec.self, forKey: .start)
        end = try c.decodeIfPresent(TargetSpec.self, forKey: .end)
        button = try c.decodeIfPresent(String.self, forKey: .button)
        count = try c.decodeIfPresent(UInt8.self, forKey: .count)
        value = try c.decodeIfPresent(String.self, forKey: .value)
        text = try c.decodeIfPresent(String.self, forKey: .text)
        key = try c.decodeIfPresent(String.self, forKey: .key)
        phase = try c.decodeIfPresent(String.self, forKey: .phase)
        direction = try c.decodeIfPresent(String.self, forKey: .direction)
        amount = try c.decodeIfPresent(Double.self, forKey: .amount)
        durationMs = try c.decodeIfPresent(UInt64.self, forKey: .durationMs)
        steps = try c.decodeIfPresent(UInt16.self, forKey: .steps)
        actionName = try? c.decodeIfPresent(String.self, forKey: .action)
        mouseAction = try? c.decodeIfPresent(MouseRequest.self, forKey: .action)
        attr = try c.decodeIfPresent(AttributeRequest.self, forKey: .attr)
        state = try c.decodeIfPresent(String.self, forKey: .state)
    }

    enum CodingKeys: String, CodingKey {
        case prompt, permission, app, interactive, compact, depth, focused, window, urls
        case bundleId = "bundle_id"
        case appPath = "app_path"
        case contentBoundaries = "content_boundaries"
        case session
        case screenshotPath = "screenshot_path"
        case path, annotate, annotations, target, start, end, button, count, value, text, key, phase
        case direction, amount
        case durationMs = "duration_ms"
        case steps, action, attr, state
    }
}

