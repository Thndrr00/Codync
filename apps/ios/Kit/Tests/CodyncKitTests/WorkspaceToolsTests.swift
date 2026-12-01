import Foundation
import Testing
@testable import CodyncKit

@Test func aWorkspaceFileBeyondTheLimitIsRefused() {
    #expect(!WorkspaceLimits.isTooLarge(WorkspaceLimits.maxFile))
    #expect(WorkspaceLimits.isTooLarge(WorkspaceLimits.maxFile + 1))
}

@Test func decodesWorkspaceSnapshotDiffAndApproval() throws {
    let diff = try JSONDecoder().decode(WorkspaceSnapshotDiff.self, from: Data(#"""
    {"snapshotId":"s1","added":[{"path":"new.md","size":4}],"modified":[],"deleted":[{"path":"old.md","size":2}],"files":2,"bytes":6}
    """#.utf8))
    #expect(diff.added.map(\.path) == ["new.md"])
    #expect(diff.deleted.map(\.path) == ["old.md"])

    let approval = try JSONDecoder().decode(WorkspaceApproval.self, from: Data(#"""
    {"approvalId":"a1","summary":"Restore 1 file","kind":"snapshot.restore","details":{"paths":["old.md"]},"expiresAt":1}
    """#.utf8))
    #expect(approval.summary == "Restore 1 file" && approval.kind == "snapshot.restore")
}

@Test func workspaceRequestLeavesUnsetFieldsOutOfTheWireBody() throws {
    let body = WorkspaceRequest(botId: "b1")
    let data = try JSONEncoder().encode(body)
    let object = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
    #expect(object["botId"] as? String == "b1")
    #expect(object["path"] == nil)
    #expect(object["candidateIds"] == nil)
}

@Test func decodesComputerHealthWithoutInventingMissingServiceMemory() throws {
    let health = try JSONDecoder().decode(ComputerHealthPanel.self, from: Data(#"""
    {"health":{"ramUsedPercent":42,"cpu":7.5,"level":"normal"},"diskTotal":1000,"diskFree":400,
     "services":[{"id":"n8n","name":"n8n","state":"running","pid":12,"rss":null}],
     "disk":{"services":[],"total":0},"largeFiles":[],"ports":{"ports":[],"note":"none"},
     "cleanup":{"candidates":[],"bytes":0}}
    """#.utf8))
    #expect(health.health.ramUsedPercent == 42)
    #expect(health.services.first?.rss == nil)
    #expect(health.cleanup.candidates.isEmpty)
}
