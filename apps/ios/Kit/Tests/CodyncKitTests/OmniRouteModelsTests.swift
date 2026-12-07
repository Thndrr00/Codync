import Foundation
import Testing
@testable import CodyncKit

@Test func omniRouteModelsDecodesTheListAndAnOptionalReason() throws {
    let list = try JSONDecoder().decode(OmniRouteModels.self, from: Data(#"{"models":["auto","openai/gpt-6"],"error":null}"#.utf8))
    #expect(list.models == ["auto", "openai/gpt-6"])
    #expect(list.error == nil)

    // No key yet: the host answers an empty list and says why.
    let refused = try JSONDecoder().decode(OmniRouteModels.self, from: Data(#"{"models":[],"error":"Set the OmniRoute key first."}"#.utf8))
    #expect(refused.models.isEmpty)
    #expect(refused.error == "Set the OmniRoute key first.")

    // A host from before the field existed: no error key at all.
    let older = try JSONDecoder().decode(OmniRouteModels.self, from: Data(#"{"models":["auto"]}"#.utf8))
    #expect(older.models == ["auto"])
    #expect(older.error == nil)
}
