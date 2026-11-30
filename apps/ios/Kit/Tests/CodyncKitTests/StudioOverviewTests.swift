import Foundation
import Testing
@testable import CodyncKit

// Not compiled on this PC (no Xcode): the shape mirrors the host's `studioOverview` answer.

@Test func aStudioOverviewDecodesWhatEveryClientShows() throws {
    let answer = Data(#"""
    {"state":"running","version":"0.27.1","space":2048,"error":null,
     "projects":[{"id":"acme","name":"Acme"}],
     "catalog":{"skills":2,"skillNames":["Logo","Deck"],"templates":1,"templateNames":["Pitch"],
                "plugins":3,"media":{"images":4,"videos":1}},
     "renders":[{"id":"r1","projectName":"Acme","kind":"pdf","state":"running","progress":0.5}],
     "backups":[{"name":"1-manual.zip","size":9,"createdAt":1763913600000}],
     "update":{"installed":"0.27.1","latest":"0.27.2","available":true,"phase":"idle"}}
    """#.utf8)
    let overview = try #require(StudioOverview.decode(in: answer))
    #expect(overview.stateLabel == "Running")
    #expect(overview.projects == [StudioOverview.Project(id: "acme", name: "Acme")])
    #expect(overview.catalog.skillNames == ["Logo", "Deck"])
    #expect(overview.renders.first?.progress == 0.5)
    #expect(overview.backups.first?.size == 9)
    #expect(overview.update.available)
    #expect(overview.countLine(2, names: ["Logo", "Deck", "Poster", "Menu"]) == "2 · Logo, Deck, Poster")
}

@Test func anOlderStudioOverviewLeavesTheEmptySectionsOut() throws {
    let overview = try #require(StudioOverview.decode(in: Data(#"{"state":"stopped"}"#.utf8)))
    #expect(overview.stateLabel == "Stopped")
    #expect(overview.projects.isEmpty)
    #expect(overview.renders.isEmpty)
    #expect(overview.backups.isEmpty)
    #expect(overview.catalog.skills == nil)
    #expect(overview.countLine(nil, names: []) == "Not reported")
    #expect(!overview.update.available)
}

@Test func anAnswerThatIsNotAnOverviewIsNone() {
    #expect(StudioOverview.decode(in: Data("[]".utf8)) == nil)
    #expect(StudioOverview.decode(in: Data("not json".utf8)) == nil)
}


@Test func studioBrowserDecodesOpaqueNavigationAndText() throws {
    let data = Data(#"{"title":"Files","items":[{"id":"opaque","label":"home.html","detail":"File","request":{"projectId":"acme","fileId":"hashed"}}],"content":null}"#.utf8)
    let page = try JSONDecoder().decode(StudioBrowserPage.self, from: data)
    #expect(page.items[0].request["fileId"] == "hashed")
    #expect(page.items[0].label == "home.html")
    #expect(page.content == nil)
}
