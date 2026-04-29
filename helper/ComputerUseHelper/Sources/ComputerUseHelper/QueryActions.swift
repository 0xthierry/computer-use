import ApplicationServices
import Foundation

func getAttribute(target: TargetSpec, attr: AttributeRequest) throws -> EncodableValue {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    let name = attr.text ?? attr.named ?? "value"
    switch name {
    case "text", "value": return .string(readableValue(element))
    case "box": return .frame(elementFrame(element))
    default: return .string(stringAttribute(element, name) ?? readableValue(element))
    }
}

func isState(target: TargetSpec, state: String) throws -> Bool {
    guard let element = try resolveElement(target: target) else {
        throw ErrorBody(code: "stale_ref", message: "Could not resolve target element")
    }
    switch state {
    case "enabled": return boolAttribute(element, kAXEnabledAttribute) ?? false
    case "focused": return boolAttribute(element, kAXFocusedAttribute) ?? false
    case "visible": return elementFrame(element) != nil
    default: return false
    }
}

enum EncodableValue: Encodable {
    case string(String?)
    case frame(Frame?)

    func encode(to encoder: Encoder) throws {
        switch self {
        case .string(let value): try StringData(value: value).encode(to: encoder)
        case .frame(let value): try BoxData(value: value).encode(to: encoder)
        }
    }
}
