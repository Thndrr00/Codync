import Foundation
import Testing
@testable import CodyncKit

/// The phone apps and the desktop read the same JSON catalogs; this keeps each of them honest
/// before a missing key turns into English text in the middle of a translated screen.
struct LanguageCatalogTests {
    private static let complete = ["zh-Hant", "ja", "ko", "fr", "de", "es", "pt-BR", "ru"]

    private var directory: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Sources/CodyncKit/Resources/Languages")
            .standardizedFileURL
    }

    private func catalog(_ name: String) throws -> [String: String] {
        let data = try Data(contentsOf: directory.appendingPathComponent("\(name).json"))
        return try JSONDecoder().decode([String: String].self, from: data)
    }

    private func tokens(_ text: String) -> [String] {
        let pattern = try! NSRegularExpression(pattern: #"\{[A-Za-z0-9]+\}"#)
        let range = NSRange(text.startIndex..., in: text)
        return pattern.matches(in: text, range: range).compactMap {
            Range($0.range, in: text).map { String(text[$0]) }
        }.sorted()
    }

    @Test func everyCompleteCatalogCoversTheSourceAndKeepsItsTokens() throws {
        let source = try catalog("zh-Hans")
        for name in Self.complete {
            let translated = try catalog(name)
            #expect(Set(translated.keys) == Set(source.keys), "\(name) is missing or adds keys")
            for (key, value) in translated {
                #expect(!value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, "\(name): \(key)")
                #expect(tokens(value) == tokens(key), "\(name): \(key)")
            }
        }
    }

    /// A value the import damaged keeps an ASCII `?` where the source had a non-ASCII letter
    /// (`einschlie?en` for `einschließen`). A key only ever carries the `?` it was written with.
    @Test func noCatalogKeepsTheEncodingDamageThatTurnsLettersIntoQuestionMarks() throws {
        for name in ["zh-Hans"] + Self.complete {
            let translated = try catalog(name)
            for (key, value) in translated {
                #expect(!(value.contains("?") && !key.contains("?")), "\(name): \(key) → \(value)")
                #expect(value.filter { $0 == "?" }.count <= key.filter { $0 == "?" }.count, "\(name): \(key) → \(value)")
            }
        }
    }

    @Test func theArabicStartUsesRealKeysAndKeepsItsTokens() throws {
        let source = try catalog("zh-Hans")
        let arabic = try catalog("ar")
        #expect(!arabic.isEmpty)
        for (key, value) in arabic {
            #expect(source[key] != nil, "ar: unknown key \(key)")
            #expect(!value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, "ar: \(key)")
            #expect(tokens(value) == tokens(key), "ar: \(key)")
        }
        #expect(arabic["Settings"] != nil)
        #expect(arabic["English"] == "English", "language menus keep native names")
        // Every screen's shared chrome stays translated as the catalog grows; a new screen adds its words here.
        let chrome = [
            "Activity", "Add", "Agent", "Ask me", "Back", "Bots", "Cancel", "Close", "Computers", "Continue", "Copy",
            "Default", "Delete", "Deny", "Details", "Done", "Library", "Loading…", "Memory", "Model", "Name", "Needs you",
            "Report a problem", "Reply", "Retry", "Routines", "Save", "Search", "Settings", "Screenshot", "This computer",
            "Turn {n}", "Usage", "Voice", "{n} tokens",
            // The report, subscription, brand kits, extensions health, team, routine tools and saved replies screens.
            "Approve", "Chat", "Connectors", "Credentials", "Edit", "Error", "Failed", "Off", "On", "Owner", "Pause",
            "Review", "Revoke", "Rotate", "Rules", "Saving…", "Sending…", "Signed in", "Stopped", "Storage", "Tasks",
            "This bot", "Working", "active", "Active", "Check again", "Checking…",
        ]
        for key in chrome {
            #expect(arabic[key]?.isEmpty == false, "ar: \(key) is still English")
        }
    }

    /// Arabic mirrors the layout, so a value is written in Arabic: an English word left in it
    /// reads the wrong way round inside a right-to-left row. Only the names kept in their own
    /// script (English in the language menu, OpenDesign the studio) stay as written.
    @Test func theArabicValuesAreWrittenInArabicAndKeepTheirDirection() throws {
        let arabic = try catalog("ar")
        let script = try NSRegularExpression(pattern: #"[\u0600-\u06FF]"#)
        let latin = try NSRegularExpression(pattern: #"[A-Za-z]{2,}"#)
        let native: Set<String> = ["English", "OpenDesign"]
        for (key, value) in arabic where !native.contains(value) {
            let range = NSRange(value.startIndex..., in: value)
            #expect(script.firstMatch(in: value, range: range) != nil, "ar: \(key) → \(value) is still English")
            #expect(!value.contains("\u{FFFD}"), "ar: \(key) → \(value)")
            // A product name or a path may sit inside an Arabic sentence; a Latin sentence may not.
            let words = value.split(separator: " ").filter { $0.count > 2 && $0.allSatisfy { $0.isASCII && ($0.isLetter || $0 == "." || $0 == "-") } }
            #expect(words.count <= 3, "ar: \(key) → \(value)")
        }
    }
}
