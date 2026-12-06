import Foundation
import Testing
@testable import CodyncKit

@Test func serviceCatalogDecodesNamesAddressesAndDefaults() throws {
    let data = Data(#"""
    {"services":{
      "gitea":{"name":"Gitea","url":"https://git.example.com/","auth":"own","autoUpdate":true,
        "version":"1.22.0","latest":"1.23.0","checkedAt":1700000000000,"error":null,"updateAvailable":true},
      "paperless":{"name":"Paperless-ngx","url":null,"auth":"app","autoUpdate":false,
        "version":null,"latest":null,"checkedAt":null,"error":"No address yet","updateAvailable":false},
      "umami":{"url":null}
    }}
    """#.utf8)
    let catalog = try JSONDecoder().decode(ServiceCatalog.self, from: data)
    #expect(catalog.services.map(\.name) == ["Gitea", "Paperless-ngx", "umami"])
    let gitea = try #require(catalog.services.first)
    #expect(gitea.url == "https://git.example.com/")
    #expect(gitea.version == "1.22.0")
    #expect(gitea.updateAvailable)
    let paperless = catalog.services[1]
    #expect(paperless.url == nil)
    #expect(paperless.auth == "app")
    #expect(paperless.error == "No address yet")
    #expect(catalog.services[2].name == "umami")
    #expect(catalog.services[2].auth == "own")
    #expect(catalog.services[2].autoUpdate)
}

@Test func serviceCatalogDecodesTheDefaultAddressOnlyWhenTheComputerKnowsOne() throws {
    let data = Data(#"""
    {"services":{
      "omniroute":{"url":null,"defaultUrl":"http://127.0.0.1:20128/"},
      "penpot":{"url":null,"defaultUrl":null},
      "umami":{"url":null}
    }}
    """#.utf8)
    let catalog = try JSONDecoder().decode(ServiceCatalog.self, from: data)
    let byID = Dictionary(uniqueKeysWithValues: catalog.services.map { ($0.id, $0) })
    #expect(byID["omniroute"]?.defaultUrl == "http://127.0.0.1:20128/")
    #expect(byID["penpot"]?.defaultUrl == nil)
    #expect(byID["umami"]?.defaultUrl == nil)
}
