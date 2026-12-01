import Testing
@testable import CodyncKit

@Suite("Attention and branches")
struct AttentionAndBranchTests {
    @Test func attentionItemsDecodeTheirKindActionsAndSnooze() throws {
        let json = #"""
        {"key":"review:bot:a1","kind":"review","botId":"bot","botName":"Critic","title":"Artifact waiting for review","detail":"Report","since":1200,"actions":["approve","reject","snooze"],"snoozedUntil":9000}
        """#.data(using: .utf8)!
        let item = try JSONDecoder().decode(AttentionItem.self, from: json)
        #expect(item.kind == .review)
        #expect(item.actions == [.approve, .reject, .snooze])
        #expect(item.isSnoozed)
        #expect(item.id == "review:bot:a1")
    }

    @Test func aBranchNamesItsThreadAndState() throws {
        let json = #"""
        {"id":"b1","botId":"bot","name":"Parser","color":"violet","state":"working","parentSeq":3,"parentText":"Rewrite it","createdAt":1,"updatedAt":2,"summary":""}
        """#.data(using: .utf8)!
        let branch = try JSONDecoder().decode(Branch.self, from: json)
        #expect(branch.threadId == "branch:b1")
        #expect(branch.isOpen)
        #expect(branch.stateTitle == "Working")
    }

    @Test func aSavedViewDecodesItsNarrowingAndLiveCount() throws {
        let json = #"""
        {"id":"v1","name":"My reviewers","filter":"attention","model":"opus","section":"Work","computerId":"c1","count":2}
        """#.data(using: .utf8)!
        let view = try JSONDecoder().decode(RosterView.self, from: json)
        #expect(view.id == "v1")
        #expect(view.filter == .attention)
        #expect(view.model == "opus")
        #expect(view.section == "Work")
        #expect(view.computerId == "c1")
        #expect(view.count == 2)
    }

    @Test func outlineTurnsKeepTheirErrorsAndDuration() throws {
        let json = #"""
        {"turns":[{"turn":2,"title":"Fix it","entryId":"e1","startedAt":1,"endedAt":2,"durationMs":1000,"status":"error","tools":[],"artifacts":[],"approvals":1,"pendingApprovals":0,"errors":["Tool failed"]}],"totals":{"turns":1,"durationMs":1000,"tools":0,"artifacts":0,"approvals":1,"errors":1}}
        """#.data(using: .utf8)!
        let outline = try JSONDecoder().decode(ConversationOutline.self, from: json)
        #expect(outline.turns.first?.status == .error)
        #expect(outline.turns.first?.errors == ["Tool failed"])
        #expect(outline.totals.errors == 1)
    }
}
