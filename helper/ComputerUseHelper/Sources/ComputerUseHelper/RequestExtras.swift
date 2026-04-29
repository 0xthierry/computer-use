import Foundation

struct AttributeRequest: Decodable {
    let text: String?
    let named: String?

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if let string = try? container.decode(String.self) {
            text = string
            named = nil
            return
        }
        let object = try decoder.container(keyedBy: CodingKeys.self)
        text = try object.decodeIfPresent(String.self, forKey: .text)
        named = try object.decodeIfPresent(String.self, forKey: .named)
    }

    enum CodingKeys: String, CodingKey { case text, named }
}

struct MouseRequest: Decodable {
    let kind: String
    let x: Double?
    let y: Double?
    let dx: Double?
    let dy: Double?
    let button: String?
    let count: UInt8?
}
