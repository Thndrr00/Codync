import Foundation
import Testing
@testable import CodyncKit

@Test func routineToolsDecodeActionsFieldsAndDiff() throws {
    let data = Data(#"""
    {"section":"compare","cards":[
      {"title":"Side by side","detail":"","columns":[{"title":"First","detail":"Started: 1"}],"actions":[
        {"name":"restoreOutput","label":"Restore","values":{"runId":"run-a","section":"compare"},"fields":[]}
      ]},
      {"title":"What changed","detail":"− old\n+ new","diff":true,"actions":[
        {"name":"compare","label":"Show","values":{},"fields":[
          {"key":"runA","label":"First run","value":"run-a","options":[{"value":"run-a","label":"A"}]}
        ],"submitOnChange":true}
      ]}
    ]}
    """#.utf8)
    let page = try JSONDecoder().decode(RoutineTools.self, from: data)
    #expect(page.cards.count == 2)
    #expect(page.cards[0].columns?.first?.title == "First")
    #expect(page.cards[0].actions[0].values["runId"] == .string("run-a"))
    #expect(page.cards[1].diff == true)
    #expect(page.cards[1].actions[0].submitOnChange == true)
    #expect(page.cards[1].actions[0].fields[0].options.first?.value == "run-a")
}
