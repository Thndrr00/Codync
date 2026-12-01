import Foundation
import Testing
@testable import CodyncKit

@Test func memoryToolsPreserveHashesAndEditableArguments() throws {
    let data = Data(#"{"id":"save","label":"Edit","args":{"base":"sha256","shared":"false"},"confirmation":"","fields":[{"key":"content","label":"Note","value":"Current note","multiline":true,"options":[]}]}"#.utf8)
    let action = try JSONDecoder().decode(MemoryWorkbenchAction.self, from: data)
    #expect(action.initialArguments == ["base": "sha256", "shared": "false", "content": "Current note"])
    #expect(action.fields[0].multiline)
}

@Test func memoryToolsDecodeEverySectionTheHostAdds() throws {
    let data = Data(#"""
    {"sections":[
      {"id":"provenance","title":"Belief sources","detail":"Where it came from","items":[
        {"id":"bot:home.md","title":"home.md","detail":"user · high confidence","text":"Source: a message","links":[],
         "actions":[{"id":"beliefForget","label":"Forget","args":{"file":"home.md","shared":"false","base":"sha256"},"confirmation":"Forget this belief?","fields":[{"key":"reason","label":"Why","value":"","multiline":false,"options":[]}]}]}
      ],"actions":[]},
      {"id":"context","title":"Context","detail":"What opens the session","items":[],"actions":[
        {"id":"contextSource","label":"Leave out","args":{"source":"notesIndex","omit":"true"},"confirmation":"","fields":[]}
      ]},
      {"id":"bench","title":"Benchmark","detail":"Fixed conversation","items":[],"actions":[]},
      {"id":"packs","title":"Knowledge packs","detail":"Read-only knowledge","items":[],"actions":[]}
    ]}
    """#.utf8)
    let view = try JSONDecoder().decode(MemoryWorkbench.self, from: data)
    #expect(view.sections.map(\.id) == ["provenance", "context", "bench", "packs"])
    #expect(view.sections[0].items[0].actions[0].confirmation == "Forget this belief?")
    #expect(view.sections[1].actions[0].args["omit"] == "true")
}
