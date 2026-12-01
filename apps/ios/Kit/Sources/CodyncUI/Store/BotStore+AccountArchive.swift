import CodyncKit
import CoreFoundation
import Foundation

extension BotStore {
    /// This computer's whole account as one portable JSON file (`exportAccount`).
    public func exportAccount() async throws -> Data {
        try await ready().transport.call("exportAccount", body: Data("{}".utf8), timeout: 120)
    }

    /// What importing `file` would do; `sections` empty means all of them.
    public func previewAccountImport(file: Data, sections: Set<String>, resolution: String,
                                     cwd: String) async throws -> AccountImportPreview {
        try await ready().call("previewAccountImport", AccountArchiveBody(
            file: file, sections: sections, resolution: resolution, cwd: cwd), timeout: 120)
    }

    /// Imports `file` with the conflicts already chosen in the preview.
    public func importAccount(file: Data, sections: Set<String>, resolution: String,
                              cwd: String) async throws -> AccountImportReport {
        try await ready().call("importAccount", AccountArchiveBody(
            file: file, sections: sections, resolution: resolution, cwd: cwd), timeout: 120)
    }
}

/// The file's own JSON, kept opaque: the host owns its shape and version. `sections` is sent in the file's own order,
/// so bots come before the routines, memory and collections that go into them.
private struct AccountArchiveBody: Encodable {
    let archive: RawJSON
    let sections: [String]
    let resolution: String
    let cwd: String?

    init(file: Data, sections: Set<String>, resolution: String, cwd: String) throws {
        archive = try RawJSON(json: file)
        self.sections = ["bots", "routines", "memory", "artifacts", "settings"].filter(sections.contains)
        self.resolution = resolution
        let folder = cwd.trimmingCharacters(in: .whitespacesAndNewlines)
        self.cwd = folder.isEmpty ? nil : folder
    }
}

/// JSON from a file, encoded back unchanged enough for the host's parser.
private enum RawJSON: Codable {
    case object([String: RawJSON])
    case array([RawJSON])
    case string(String)
    case number(Double)
    case bool(Bool)
    case null

    init(json data: Data) throws {
        try self.init(any: try JSONSerialization.jsonObject(with: data))
    }

    init(any value: Any) throws {
        switch value {
        case let object as [String: Any]:
            self = .object(try object.mapValues { try RawJSON(any: $0) })
        case let array as [Any]:
            self = .array(try array.map { try RawJSON(any: $0) })
        case is NSNull:
            self = .null
        case let flag as NSNumber where CFGetTypeID(flag) == CFBooleanGetTypeID():
            self = .bool(flag.boolValue)
        case let number as NSNumber:
            self = .number(number.doubleValue)
        case let text as String:
            self = .string(text)
        default:
            throw AccountArchiveError.notAnAccountFile
        }
    }

    init(from decoder: Decoder) throws {
        let box = try decoder.singleValueContainer()
        if box.decodeNil() { self = .null }
        else if let flag = try? box.decode(Bool.self) { self = .bool(flag) }
        else if let number = try? box.decode(Double.self) { self = .number(number) }
        else if let text = try? box.decode(String.self) { self = .string(text) }
        else if let array = try? box.decode([RawJSON].self) { self = .array(array) }
        else if let object = try? box.decode([String: RawJSON].self) { self = .object(object) }
        else { throw AccountArchiveError.notAnAccountFile }
    }

    func encode(to encoder: Encoder) throws {
        var box = encoder.singleValueContainer()
        switch self {
        case let .object(object): try box.encode(object)
        case let .array(array): try box.encode(array)
        case let .string(text): try box.encode(text)
        case let .number(number):
            // Whole numbers stay integers: a limit or a timestamp doesn't become `1000.0` on the way in.
            if number == number.rounded(), abs(number) < 9_007_199_254_740_992 {
                try box.encode(Int64(number))
            } else {
                try box.encode(number)
            }
        case let .bool(flag): try box.encode(flag)
        case .null: try box.encodeNil()
        }
    }
}

private enum AccountArchiveError: LocalizedError {
    case notAnAccountFile
    var errorDescription: String? { "That file isn't a Codync account file." }
}
