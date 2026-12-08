import Foundation
import Testing
@testable import CodyncKit

struct ComputerActivityTests {
    @Test func activityRowsDecodeEveryFieldInTheHostsOrder() throws {
        let wire = """
        {"items":[
          {"id":7,"botId":"b1","action":"type_login","actorKind":"bot","actorId":"b1","result":"success",
           "createdAt":1700000000000,"conversationId":"b1","detail":"GitHub · 12 characters","requestId":""},
          {"id":8,"botId":"b1","action":"computer.control_taken","actorKind":"person","actorId":"phone",
           "result":"success","createdAt":1700000001000,"conversationId":"b1","detail":"a person took control","requestId":"r1"}
        ]}
        """
        let page = try JSONDecoder().decode(ComputerActivityPage.self, from: Data(wire.utf8))
        #expect(page.items.count == 2)
        #expect(page.items[0].id == 7)
        #expect(page.items[0].detail == "GitHub · 12 characters", "a secret keeps its name and length")
        #expect(page.items[1].requestId == "r1", "a control event keeps its help request")
        #expect(page.items[1].actorKind == "person")
        #expect(page.items.map(\.id) == [7, 8], "newest first as the host sends them")
    }

    @Test func anEmptyTrailDecodesToNoRows() throws {
        let page = try JSONDecoder().decode(ComputerActivityPage.self, from: Data(#"{"items":[]}"#.utf8))
        #expect(page.items.isEmpty)
        #expect(page == ComputerActivityPage())
    }

    @Test func anOlderHostWithoutDetailOrTakeoverFieldsStillDecodes() throws {
        let wire = #"{"id":3,"botId":"b1","action":"click","result":"failed","createdAt":5}"#
        let row = try JSONDecoder().decode(ComputerActivity.self, from: Data(wire.utf8))
        #expect(row.id == 3)
        #expect(row.result == "failed")
        #expect(row.detail.isEmpty)
        #expect(row.conversationId.isEmpty)
        #expect(row.requestId.isEmpty)
    }
}
