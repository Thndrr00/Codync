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

@Test func aNestedFolderIsNamedByItsOwnFolderNotItsWholePath() throws {
    let nested = try bot(#"{"id":"b","status":"idle","cwd":"/work/clients/acme"}"#)
    #expect(nested.rosterProject == "/work/clients/acme", "the grouping key stays the full path")
    #expect(nested.rosterProjectName == "acme")
    let windows = try bot(#"{"id":"b","status":"idle","cwd":"C:\\work\\acme"}"#)
    #expect(windows.rosterProjectName == "acme")
    #expect(try bot(#"{"id":"g","kind":"group","status":"idle"}"#).rosterProjectName == "Group chats")
}

@Test func aWaitInTheMainChatLeavesNoThreadToOpen() throws {
    let waiting = try bot(#"{"id":"b","status":"needsInput","needsYou":true,"needsYouThread":null}"#)
    #expect(RosterFilter.attention.matches(waiting, query: ""))
    #expect(waiting.needsYouThread == nil)
}
