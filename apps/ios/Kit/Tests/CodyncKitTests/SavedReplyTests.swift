import Foundation
import Testing
@testable import CodyncKit

@Test func savedRepliesDecodeGlobalScopeAndPreserveCode() throws {
    let data = Data(#"{"id":"r1","botId":null,"name":"Code","text":"```swift\nlet x = 1\n```\n","future":true}"#.utf8)
    let reply = try JSONDecoder().decode(SavedReply.self, from: data)
    #expect(reply.botId == nil)
    #expect(reply.text == "```swift\nlet x = 1\n```\n")
}
