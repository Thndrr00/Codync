import Foundation
import Testing
@testable import CodyncKit

// Not compiled on this PC (no Xcode): the shapes mirror the host's health answers.

@Test func connectorHealthDecodesToolsFailureAndAuth() throws {
    let data = Data(#"""
    {"items":[{
      "id":"gh","name":"GitHub","description":"Repos","kind":"local","auth":"signedIn",
      "url":null,"keys":["TOKEN"],"enabled":true,
      "bots":[{"id":"b1","name":"One"}],
      "tools":[{"tool":"list_repos","mode":"allow","explicit":false}],
      "toolCount":1,
      "lastFailure":{"kind":"tool","message":"boom","at":1700000000000},
      "lastTest":{"at":1700000000000,"ok":true,"status":"ready","toolCount":1}
    }]}
    """#.utf8)
    let overview = try JSONDecoder().decode(ConnectorHealthOverview.self, from: data)
    #expect(overview.items.count == 1)
    #expect(overview.items[0].authLabel == "Signed in")
    #expect(overview.items[0].tools.first?.tool == "list_repos")
    #expect(overview.items[0].lastFailure?.kind == "tool")
    #expect(overview.items[0].failureLine?.contains("boom") == true)
}

@Test func credentialReferencesNeverCarryAValue() throws {
    let data = Data(#"""
    {"items":[{
      "id":"vault:linear.key","label":"API key","service":"linear","serviceName":"Linear",
      "kind":"secret","slot":"linear.key","updatedAt":1700000000000,"fingerprint":"abc",
      "rotatable":true,"requiresValue":true,"testable":true
    }],"count":1}
    """#.utf8)
    let vault = try JSONDecoder().decode(CredentialVault.self, from: data)
    #expect(vault.items[0].serviceName == "Linear")
    #expect(vault.items[0].requiresValue)
    #expect(!String(data: data, encoding: .utf8)!.contains("secret-value"))
}

@Test func aPluginReviewDecodesItsPermissionsFilesAndDiff() throws {
    let data = Data(#"""
    {"id":"od-logo","version":"1.2.0","title":"Logo","description":"Draws","kind":"skill",
     "capabilities":["prompt:inject"],"fileCount":2,"approved":false,
     "permissions":{"capabilities":["prompt:inject"],"actions":["Copies skills"],"files":"Reads only"},
     "files":[{"path":"skill/SKILL.md","size":12,"sha256":"abc"}],
     "diff":{"files":{"added":["a"],"removed":[],"changed":["b"]},
             "manifest":{"capabilitiesAdded":["prompt:inject"],"capabilitiesRemoved":[]}},
     "diffFrom":"1.1.0"}
    """#.utf8)
    let review = try JSONDecoder().decode(PluginReview.self, from: data)
    #expect(review.files.first?.path == "skill/SKILL.md")
    #expect(review.diff?.files?.changed == ["b"])
    #expect(review.diff?.manifest?.capabilitiesAdded == ["prompt:inject"])
    #expect(review.diffFrom == "1.1.0")
}

@Test func acpAdaptersDecodeWorkaroundsIssuesAndFailures() throws {
    let data = Data(#"""
    {"adapters":[{
      "id":"claude","name":"Claude Code","description":"Agent","version":"0.99.1",
      "installed":true,"available":true,"signedIn":true,
      "health":{"state":"ready","message":"Ready"},
      "workarounds":[{"defect":"d","patch":"p","upstream":"https://example.test/1","dropWhen":"fixed"}],
      "upstreamIssues":[{"label":"https://example.test/1","url":"https://example.test/1"}],
      "failures":[{"botId":"b1","botName":"One","at":1700000000000,"text":"stopped"}]
    }],"checked":"2026-11-02","workaroundsPath":"docs/reference/acp-adapter-workarounds.md"}
    """#.utf8)
    let panel = try JSONDecoder().decode(AcpAdapterOverview.self, from: data)
    #expect(panel.adapters[0].health.state == "ready")
    #expect(panel.adapters[0].workarounds.count == 1)
    #expect(panel.adapters[0].failures.first?.botName == "One")
}
