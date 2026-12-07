import Foundation
import Testing
@testable import CodyncKit

/// A message's edit history (`messageEdits`, `messageEditDiff`, `restoreMessage`) and a project's prompt templates
/// (`promptTemplates`, `previewPromptTemplate`) decode as the host sends them.
@Test func aMessagesHistoryAndAPromptTemplateDecode() throws {
    let history = try JSONDecoder().decode(
        MessageEditsAnswer.self,
        from: Data(#"{"current":2,"versions":[{"version":2,"at":10,"chars":12,"current":true},{"version":1,"at":0,"chars":9,"current":false}],"chars":12}"#.utf8))
    #expect(history.current == 2)
    #expect(history.versions.map(\.version) == [2, 1])
    #expect(history.versions.first?.current == true)

    let template = try JSONDecoder().decode(
        PromptTemplate.self,
        from: Data(#"{"id":"t","project":"/p","name":"Review","description":"","text":"Review {{file}}","variables":[{"name":"file","description":"","required":true}],"missing":["file"]}"#.utf8))
    #expect(template.variables.map(\.name) == ["file"])
    #expect(template.missing == ["file"])
}

/// Attachments: the limits a host announces, and the one problem named first.
@Test func attachmentLimitsNameTheFirstProblem() {
    let limits = AttachmentLimits(maxFileSize: 4 * 1024 * 1024, maxFiles: 2, maxTotal: 6 * 1024 * 1024)
    #expect(limits.problem([(name: "a", size: 10)]) == nil)
    #expect(limits.problem([(name: "a", size: 5 * 1024 * 1024)]) == "a is larger than 4 MB.")
    #expect(limits.problem([(name: "a", size: 1), (name: "b", size: 1), (name: "c", size: 1)]) == "A message carries at most 2 files.")
    #expect(limits.problem([(name: "a", size: 4 * 1024 * 1024), (name: "b", size: 4 * 1024 * 1024)]) == "These files weigh more than 6 MB together.")
    #expect(AttachmentLimits.standard.maxFiles == 20)
}

/// `MessageEditsAnswer` mirrors the host's `messageEdits` shape.
private struct MessageEditsAnswer: Decodable {
    var current: UInt32
    var versions: [MessageVersion]
    var chars: Int
}