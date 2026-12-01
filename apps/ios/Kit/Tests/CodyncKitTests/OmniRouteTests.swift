import Foundation
import Testing
@testable import CodyncKit

private func bot(_ json: String) throws -> Bot { try JSONDecoder().decode(Bot.self, from: Data(json.utf8)) }

private func body(_ draft: BotDraft) throws -> [String: Any] {
    try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(BotUpdate(draft: draft))) as? [String: Any])
}

@Test func aBotDecodesItsOmniRouteRouteAndAnOlderHostHasNone() throws {
    let now = try bot(#"{"id":"b","backend":"claude","omniroute":{"mode":"now","model":null,"autostart":true}}"#)
    #expect(now.omniroute?.mode == .now)
    #expect(now.omniroute?.model == nil)
    #expect(now.omniroute?.autostart == true)
    let quota = try bot(#"{"id":"b","backend":"codex","omniroute":{"mode":"onQuota","model":"glm/glm-5.2","autostart":false}}"#)
    #expect(quota.omniroute?.mode == .onQuota)
    #expect(quota.omniroute?.model == "glm/glm-5.2")
    #expect(quota.omniroute?.autostart == false)
    let older = try bot(#"{"id":"b"}"#)
    #expect(older.omniroute == nil)
    // Nothing the host doesn't have is sent back.
    #expect(try body(BotDraft(older))["omniroute"] == nil)
}

@Test func aNewDraftStartsOffAndItsRouteIsSentAsItStands() throws {
    let draft = BotDraft(name: "Scout", backend: "claude")
    #expect(draft.omniroute == nil, "a new bot sends nothing, so the host's default (off) holds")
    var on = draft
    on.omniroute = OmniRouteSettings(mode: .onQuota, model: "auto", autostart: false)
    let route = try #require(try body(on)["omniroute"] as? [String: Any])
    #expect(route["mode"] as? String == "onQuota")
    #expect(route["model"] as? String == "auto")
    #expect(route["autostart"] as? Bool == false)
}

@Test func anEmptyComboIsNotWrittenAsAnEmptyString() throws {
    var draft = BotDraft(name: "Scout", backend: "claude")
    draft.omniroute = OmniRouteSettings(mode: .now, model: nil)
    let route = try #require(try body(draft)["omniroute"] as? [String: Any])
    #expect(route["model"] == nil, "the host reads nil as OmniRoute's auto")
}

@Test func aGatewayRestIsNotTheAccounts() throws {
    let bot = try bot(#"""
    {"id":"b","backend":"claude","resting":[
      {"agent":"claude","until":9000000000000,"reason":"usageLimit","via":"omniroute"},
      {"agent":"codex","until":9000000000000,"reason":"usageLimit"}
    ]}
    """#)
    let now = Date(milliseconds: 1_000_000)
    #expect(bot.rest(of: "claude", now: now) == nil, "only the gateway step on that agent is resting")
    #expect(bot.rest(of: "claude", via: "omniroute", now: now)?.agent == "claude")
    #expect(bot.rest(of: "codex", now: now)?.agent == "codex")
    #expect(bot.rest(of: "codex", now: Date(milliseconds: 9_000_000_000_000)) == nil, "a rest is over at its time")
}
