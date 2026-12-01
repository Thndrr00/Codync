import Foundation
import Testing
@testable import CodyncKit

private func overview(taskState: String = "doing", handoffStatus: String = "running") -> String {
    """
    {
      "summary": {"bots": 2, "groups": 0, "working": 1, "needsInput": 0, "blocked": 1, "tasksOpen": 1, "handoffsActive": 1},
      "nodes": [
        {"botId": "lead", "name": "Lead", "kind": "bot", "lead": true, "hidden": false, "backend": "claude",
         "status": "working", "activity": "Reviewing", "tasks": 0,
         "budget": {"used": 10, "limit": 100, "level": "normal"}, "canPause": true, "canAskSummary": true}
      ],
      "groups": [],
      "links": [{"from": "lead", "to": "builder", "kind": "handoff", "status": "running"}],
      "blockers": [{"kind": "task", "botId": "builder", "taskId": "t1", "title": "Waiting", "detail": "API key", "since": 5}],
      "tasks": [
        {"id": "t1", "title": "Ship", "detail": "", "botId": "builder", "state": "\(taskState)",
         "createdBy": "local", "createdAt": 1, "updatedAt": 2,
         "conversation": {"botId": "builder", "entryId": "e1"},
         "evidence": [{"at": 2, "by": "builder", "text": "opened the PR"}]}
      ],
      "handoffs": [
        {"id": "h1", "taskId": "t1", "fromBotId": "lead", "toBotId": "builder", "title": "Ship",
         "context": "The context", "status": "\(handoffStatus)", "requestId": "r1", "createdAt": 1, "updatedAt": 2}
      ],
      "roles": [
        {"botId": "builder", "name": "Builder", "kind": "bot",
         "roles": [{"actor": "local", "name": "This computer", "platform": "local", "role": "owner",
                    "you": true, "assigned": false,
                    "powers": {"chat": true, "approve": true, "changeRules": true, "installExtensions": true, "viewArtifacts": true}}]}
      ],
      "roleMatrix": [
        {"role": "reader", "chat": false, "approve": false, "changeRules": false, "installExtensions": false, "viewArtifacts": true}
      ],
      "audit": [{"at": 3, "action": "A bot's role changed", "detail": "builder phone reader"}],
      "controls": [{"id": "pause", "label": "Pause", "icon": "pause.fill", "detail": "Stop the running turn.", "needs": "bot"}],
      "usage": [{"id": "claude", "name": "Claude", "percent": 24, "source": "plan", "updatedAt": 4}]
    }
    """
}

@Test func decodesTheTeamOverviewAndItsCardLinks() throws {
    let data = try JSONDecoder().decode(TeamOverview.self, from: Data(overview().utf8))
    #expect(data.summary.working == 1 && data.summary.handoffsActive == 1)
    #expect(data.nodes.first?.lead == true)
    #expect(data.nodes.first?.budget.limit == 100)
    #expect(data.links.first?.kind == "handoff")
    #expect(data.blockers.first?.taskId == "t1")
    let task = try #require(data.tasks.first)
    #expect(task.stateValue == .doing)
    #expect(task.conversation?.entryId == "e1")
    #expect(task.evidence.first?.text == "opened the PR")
    #expect(data.handoffs.first?.statusValue == .running)
    #expect(data.roles.first?.roles.first?.powers?.installExtensions == true)
    #expect(data.roleMatrix?.first?.viewArtifacts == true)
    #expect(data.audit?.first?.detail == "builder phone reader")
    #expect(data.controls.first?.needs == "bot")
    #expect(data.usage?.first?.percent == 24)
}

@Test func anUnknownTaskStateOrHandoffStatusReadsAsTheFirstState() throws {
    let data = try JSONDecoder().decode(
        TeamOverview.self,
        from: Data(overview(taskState: "later", handoffStatus: "away").utf8),
    )
    #expect(data.tasks.first?.stateValue == .todo)
    #expect(data.handoffs.first?.statusValue == .queued)
}

@Test func rolesKeepTheWireNamesAndExplainWhatEachMayDo() {
    #expect(TeamRole.operatorRole.rawValue == "operator")
    #expect(TeamRole.allCases.map(\.title) == ["Owner", "Editor", "Operator", "Reader"])
    #expect(TeamRole.reader.detail == "See artifacts only.")
    #expect(TeamTaskState.blocked.rawValue == "blocked")
    #expect(TeamHandoffStatus.cancelled.title == "Stopped")
}
