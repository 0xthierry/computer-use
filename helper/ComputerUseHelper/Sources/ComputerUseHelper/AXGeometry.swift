import ApplicationServices
import Foundation

func elementFrame(_ element: AXUIElement) -> Frame? {
    if let frame = frameAttribute(element, "AXFrame") { return frame }
    guard let position = pointAttribute(element, kAXPositionAttribute),
          let size = sizeAttribute(element, kAXSizeAttribute) else {
        return nil
    }
    return Frame(x: position.x, y: position.y, width: size.width, height: size.height)
}

func frameAttribute(_ element: AXUIElement, _ attribute: String) -> Frame? {
    guard let axValue = axValueAttribute(element, attribute) else { return nil }
    var rect = CGRect.zero
    if AXValueGetValue(axValue, .cgRect, &rect) {
        return Frame(x: rect.origin.x, y: rect.origin.y, width: rect.width, height: rect.height)
    }
    return nil
}

func pointAttribute(_ element: AXUIElement, _ attribute: String) -> CGPoint? {
    guard let axValue = axValueAttribute(element, attribute) else { return nil }
    var point = CGPoint.zero
    return AXValueGetValue(axValue, .cgPoint, &point) ? point : nil
}

func sizeAttribute(_ element: AXUIElement, _ attribute: String) -> CGSize? {
    guard let axValue = axValueAttribute(element, attribute) else { return nil }
    var size = CGSize.zero
    return AXValueGetValue(axValue, .cgSize, &size) ? size : nil
}

private func axValueAttribute(_ element: AXUIElement, _ attribute: String) -> AXValue? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, attribute as CFString, &value) == .success,
          let raw = value,
          CFGetTypeID(raw) == AXValueGetTypeID() else {
        return nil
    }
    return (raw as! AXValue)
}
