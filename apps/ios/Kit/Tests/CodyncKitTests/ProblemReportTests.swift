import Foundation
import Testing
@testable import CodyncKit

/// A report's delivery state is the host's, and a crash carries the chat and turn the app last showed.
@Suite("Problem reports and crashes", .serialized)
struct ProblemReportTests {
    @Test func aReportReadsItsDeliveryState() throws {
        let json = """
        {"id":"r","at":1,"state":"failed","attempts":2,"nextAttemptAt":30,"lastError":"The report channel did not accept the report.",
         "kind":"problem","description":"It stopped","screenshot":null}
        """
        let report = try JSONDecoder().decode(ProblemReport.self, from: Data(json.utf8))
        #expect(report.state == "failed")
        #expect(report.attempts == 2)
        #expect(report.nextAttemptAt == 30)
        #expect(report.deliveredAt == nil)
    }

    @Test func aCrashCarriesTheLastChatAndTurnIdentifiers() {
        CrashContext.remember(botId: "bot", entryId: "entry", turn: 7)
        let properties = CrashContext.properties()
        #expect(properties["bot_id"] == Analytics.Value.string("bot"))
        #expect(properties["entry_id"] == Analytics.Value.string("entry"))
        #expect(properties["turn"] == Analytics.Value.string("7"))
    }

    @Test func aCrashWithoutAVisibleTurnCarriesNoIdentifiers() {
        let defaults = UserDefaults.standard
        defaults.removeObject(forKey: "crash.bot")
        defaults.removeObject(forKey: "crash.entry")
        defaults.removeObject(forKey: "crash.turn")
        #expect(CrashContext.properties().isEmpty)
    }
}
