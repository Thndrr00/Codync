import Foundation

/// When a reply is in a language the phone has no offline voice for, read it with the best
/// installed voice instead of staying silent (OpenBot 0.70.0, #16083). Pure: no AVFoundation here.
public enum VoiceLanguageRetry {
    /// The language to try, or `nil` when the reply's own language already has a voice.
    public static func fallback(for language: String, installed: Set<String>) -> String? {
        let wanted = language.lowercased()
        if installed.contains(where: { $0.lowercased().hasPrefix(wanted) }) { return nil }
        if installed.contains(where: { $0.lowercased().hasPrefix("en") }) { return "en" }
        return nil
    }
}
