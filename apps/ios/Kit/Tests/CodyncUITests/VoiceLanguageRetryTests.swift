import Testing
@testable import CodyncUI

@Test func aMissingReplyLanguageRetriesWithEnglish() {
    #expect(VoiceLanguageRetry.fallback(for: "zh-TW", installed: ["en-US", "fr-FR"]) == "en")
    #expect(VoiceLanguageRetry.fallback(for: "ja-JP", installed: ["en-GB"]) == "en")
}

@Test func anInstalledLanguageNeedsNoRetry() {
    #expect(VoiceLanguageRetry.fallback(for: "zh", installed: ["zh-TW", "en-US"]) == nil)
    #expect(VoiceLanguageRetry.fallback(for: "en", installed: ["en-US"]) == nil)
}

@Test func noInstalledVoiceMeansNoRetry() {
    #expect(VoiceLanguageRetry.fallback(for: "ja", installed: []) == nil)
    #expect(VoiceLanguageRetry.fallback(for: "ja", installed: ["fr-FR"]) == nil)
}
