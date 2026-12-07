import Foundation

/// The search the conversation outline uses on every client: a case-insensitive match in a turn's title, a tool's
/// kind or title, an artifact's title or one of its errors.
public enum OutlineSearch {
    /// Whether `turn` holds `needle` (already lowercased and trimmed) in its title, a tool, an artifact or an error.
    public static func matches(_ turn: OutlineTurn, needle: String) -> Bool {
        let query = needle.trimmingCharacters(in: .whitespaces).lowercased()
        guard !query.isEmpty else { return true }
        if turn.title.lowercased().contains(query) { return true }
        if turn.tools.contains(where: { $0.kind.lowercased().contains(query) || $0.title.lowercased().contains(query) }) {
            return true
        }
        if turn.artifacts.contains(where: { $0.title.lowercased().contains(query) }) { return true }
        return turn.errors.contains { $0.lowercased().contains(query) }
    }
}
