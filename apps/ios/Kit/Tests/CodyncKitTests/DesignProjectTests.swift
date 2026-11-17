import Foundation
import Testing
@testable import CodyncKit

// Not compiled on this PC (no Xcode): written to mirror the Kotlin test.

@Test func botsCarryTheOpenDesignProjectTheirVisualWorkReads() throws {
    let bot = { (extra: String) in
        try JSONDecoder().decode(Bot.self, from: Data(#"{"id":"b","name":"Designer","backend":"claude","cwd":"/tmp"\#(extra)}"#.utf8))
    }
    let old = try bot("")
    #expect(old.designProject == nil, "an older host, or no project")
    let saved = try bot(#","designProject":"acme""#)
    #expect(saved.designProject == "acme")
    #expect(BotDraft(saved).designProject == "acme", "the editor starts on the saved one")
    // None clears it on the host: the update sends null rather than leaving the old id in place.
    var cleared = BotDraft(saved)
    cleared.designProject = nil
    let sent = try JSONSerialization.jsonObject(with: JSONEncoder().encode(BotUpdate(draft: cleared))) as? [String: Any]
    #expect(sent?.keys.contains("designProject") == true, "None is sent as null so the host clears the old id")
}

@Test func theOpenDesignProjectListDecodesEitherShape() {
    let list = Data(#"[{"id":"acme","name":"Acme"},{"id":"no-name"},{"name":"No id"}]"#.utf8)
    #expect(DesignProject.list(in: list).map(\.id) == ["acme", "no-name"], "an entry without an id is skipped")
    #expect(DesignProject.list(in: list).last?.name == "no-name", "a missing name shows its id")
    let wrapped = Data(#"{"projects":[{"id":"acme","name":"Acme"}]}"#.utf8)
    #expect(DesignProject.list(in: wrapped) == [DesignProject(id: "acme", name: "Acme")])
    #expect(DesignProject.list(in: Data(#"{"projects":"soon"}"#.utf8)).isEmpty, "a shape this app doesn't know is none")
}

@Test func aSharedDesignProjectNamesItsFolderItsReadersAndWhatItHolds() throws {
    let answer = Data(#"""
    {"projects":[{"id":"acme-1a2b3c4d","name":"Acme site","path":"/Users/me/acme",
                  "members":[{"id":"b1","name":"Mika"}],"artifactCount":4}]}
    """#.utf8)
    let project = try #require(SharedDesignProject.list(in: answer).first)
    #expect(project.name == "Acme site")
    #expect(project.path == "/Users/me/acme")
    #expect(project.hasMember("b1"))
    #expect(!project.hasMember("b2"))
    #expect(project.membersLine == "Mika")
    #expect(project.artifactsLine == "4 artifacts")
}

@Test func aProjectSharedWithNobodyOrFromAnOlderHostIsEmpty() throws {
    #expect(SharedDesignProject.list(in: Data(#"{"projects":"soon"}"#.utf8)).isEmpty)
    #expect(SharedDesignProject.list(in: Data("[]".utf8)).isEmpty, "a bare list is not this answer")
    let bare = try #require(SharedDesignProject.list(in: Data(#"{"projects":[{"id":"p1"}]}"#.utf8)).first)
    #expect(bare.name == "p1")
    #expect(bare.path.isEmpty)
    #expect(bare.membersLine == "Shared with nobody yet")
    #expect(bare.artifactsLine == "0 artifacts")
}
