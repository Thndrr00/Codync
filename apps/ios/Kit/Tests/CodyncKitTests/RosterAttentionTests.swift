import Foundation
import Testing
@testable import CodyncKit

private func bot(_ json: String) throws -> Bot {
    try JSONDecoder().decode(Bot.self, from: Data(json.utf8))
}

@Test func aThreadThatWaitsPutsItsAgentInNeedsYou() throws {
    let waiting = try bot(#"{"id":"b","status":"idle","needsYou":true,"needsYouThread":"doc:review"}"#)
    #expect(RosterFilter.attention.matches(waiting, query: ""))
    #expect(!RosterFilter.working.matches(waiting, query: ""))
    #expect(waiting.needsYouThread == "doc:review")
    // An older host sends only the runtime status.
    #expect(RosterFilter.attention.matches(try bot(#"{"id":"b","status":"needsInput"}"#), query: ""))
}

@Test func aWaitInTheMainChatLeavesNoThreadToOpen() throws {
    let waiting = try bot(#"{"id":"b","status":"needsInput","needsYou":true,"needsYouThread":null}"#)
    #expect(RosterFilter.attention.matches(waiting, query: ""))
    #expect(waiting.needsYouThread == nil)
}
