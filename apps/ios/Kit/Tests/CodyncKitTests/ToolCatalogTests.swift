import Foundation
import Testing
@testable import CodyncKit

private let answer = Data(#"""
{"areas":[
  {"id":"terminal","number":11,"title":"Terminal","note":"Archivos",
   "tools":[
     {"id":"fzf","name":"fzf","license":"MIT","mode":"Binario","stance":"Sí","note":"Buscador difuso","runnable":true,"installed":true,"version":"0.60.3"},
     {"id":"jq","name":"jq","license":"MIT","mode":"Binario","stance":"Sí","note":"JSON en la terminal","runnable":true,"installed":false,"version":null}
   ]},
  {"id":"search","number":4,"title":"Documentos y búsqueda","note":"Buscar",
   "tools":[
     {"id":"ripgrep","name":"ripgrep","license":"MIT","mode":"Binario","stance":"Sí","note":"grep rápido","runnable":true,"installed":true,"version":"14.1.1"}
   ]}
],"installed":2,"runnable":3,"probed":true}
"""#.utf8)

@Test func toolCatalogDecodesEveryAreaAndTool() throws {
    let catalog = try JSONDecoder().decode(ToolCatalog.self, from: answer)
    #expect(catalog.installed == 2)
    #expect(catalog.runnable == 3)
    #expect(catalog.probed)
    let terminal = try #require(catalog.areas.first)
    #expect(terminal.number == 11)
    #expect(terminal.tools.first?.version == "0.60.3")
    #expect(terminal.tools.last?.installed == false)
    #expect(terminal.installed == 1)
}

@Test func installedIsTheDefaultAndAnAreaWithNothingLeftDropsOut() throws {
    let catalog = try JSONDecoder().decode(ToolCatalog.self, from: answer)
    let shown = catalog.shown(query: "", all: false)
    #expect(shown.map(\.area.id) == ["terminal", "search"])
    #expect(shown.first?.tools.map(\.id) == ["fzf"])
}

@Test func showAllKeepsEverythingAndTheSearchMatchesWhatTheDesktopMatches() throws {
    let catalog = try JSONDecoder().decode(ToolCatalog.self, from: answer)
    #expect(catalog.shown(query: "", all: true).flatMap(\.tools).count == 3)
    #expect(catalog.shown(query: "JSON", all: true).first?.tools.map(\.id) == ["jq"])
    #expect(catalog.shown(query: "grep", all: true).first?.tools.map(\.id) == ["ripgrep"])
    #expect(catalog.shown(query: "terminal", all: false).first?.tools.map(\.id) == ["fzf"])
    #expect(catalog.shown(query: "nothing-like-this", all: true).isEmpty)
}
