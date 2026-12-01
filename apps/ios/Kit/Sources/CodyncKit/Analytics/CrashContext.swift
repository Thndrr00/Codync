import Foundation

/// Which chat and turn the app was last on, kept only so a crash MetricKit hands over on the next
/// launch joins the error to them. Identifiers only: never a message, a bot name or a prompt.
public enum CrashContext {
    private static let bot = "crash.bot"
    private static let entry = "crash.entry"
    private static let turn = "crash.turn"

    /// Remembers the visible turn as the app renders it. Cheap enough to call per message.
    public static func remember(botId: String, entryId: String, turn: Int64) {
        let defaults = UserDefaults.standard
        defaults.set(botId, forKey: bot)
        defaults.set(entryId, forKey: entry)
        defaults.set(turn, forKey: turn)
    }

    /// The identifiers for a crash event; empty when the app never showed a turn.
    static func properties() -> [String: Analytics.Value] {
        let defaults = UserDefaults.standard
        guard let botId = defaults.string(forKey: bot), !botId.isEmpty,
              let entryId = defaults.string(forKey: entry), !entryId.isEmpty
        else { return [:] }
        return [
            "bot_id": .string(botId),
            "entry_id": .string(entryId),
            "turn": .string(String(defaults.integer(forKey: turn))),
        ]
    }
}
