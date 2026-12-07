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

@Test func routineToolsDecodeAnExportFileAndAConfirmation() throws {
    let data = Data(#"""
    {"section":"compare","cards":[
      {"title":"Exported runs as CSV","detail":"runId,routineId\r\n\"r1\",\"routine\"\r\n","pre":true,"filename":"runs-bot.csv","actions":[]},
      {"title":"Restore this run's output?","detail":"It posts the reply in the chat.","warn":true,"actions":[
        {"name":"restoreOutput","label":"Restore the output","values":{"runId":"run-a","confirm":"true"},"fields":[]}
      ]}
    ]}
    """#.utf8)
    let page = try JSONDecoder().decode(RoutineTools.self, from: data)
    #expect(page.cards[0].pre == true)
    #expect(page.cards[0].filename == "runs-bot.csv")
    #expect(page.cards[0].detail.hasPrefix("runId,routineId"))
    #expect(page.cards[1].warn == true)
    #expect(page.cards[1].actions[0].values["confirm"] == .string("true"))
    // A card the host wrote before these fields decodes with them absent.
    let old = Data(#"{"section":"compare","cards":[{"title":"t","detail":"d","actions":[]}]}"#.utf8)
    let earlier = try JSONDecoder().decode(RoutineTools.self, from: old)
    #expect(earlier.cards[0].pre == nil)
    #expect(earlier.cards[0].warn == nil)
}
