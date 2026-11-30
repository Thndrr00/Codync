import Foundation
import Testing
@testable import CodyncKit

private func send(_ id: String, at: Int64, status: String, bot: String = "b", thread: String? = nil) throws -> Entry {
    let data = try JSONDecoder().decode(EntryData.self, from: Data(#"{"text":"\#(id)","status":"\#(status)"}"#.utf8))
    var entry = Entry(id: "local-\(id)", seq: Int64.max, botId: bot, rev: 0, kind: "user", turn: 0,
                      data: data, createdAt: at, updatedAt: 0)
    entry.threadId = thread
    return entry
}

@Test func aMessageWaitsBehindAnEarlierOneThatDidNotGo() throws {
    let failed = try send("failed", at: 1, status: "failed")
    let waiting = try send("waiting", at: 2, status: "waiting")
    let held = try send("held", at: 3, status: "held")
    let lane = [failed, waiting, held]
    #expect(heldByUnsent(waiting, in: lane))
    #expect(heldByUnsent(held, in: lane))
    #expect(!heldByUnsent(failed, in: lane), "the message that failed is not waiting behind itself")
    #expect(waitingBehind(failed, in: lane).map(\.id) == [waiting.id, held.id], "oldest first")
}

@Test func anotherChatOrThreadNeverHoldsThisOne() throws {
    let failed = try send("failed", at: 1, status: "failed")
    let otherBot = try send("other-bot", at: 2, status: "waiting", bot: "elsewhere")
    let otherThread = try send("other-thread", at: 2, status: "waiting", thread: "doc:x")
    #expect(!heldByUnsent(otherBot, in: [failed]))
    #expect(!heldByUnsent(otherThread, in: [failed]))
    let sameThread = try send("same-thread", at: 2, status: "waiting", thread: "doc:x")
    let failedThread = try send("failed", at: 1, status: "failed", thread: "doc:x")
    #expect(heldByUnsent(sameThread, in: [failedThread]))
}

@Test func onlyWhatComesAfterTheUnsentMessageWaits() throws {
    let before = try send("before", at: 1, status: "waiting")
    let failed = try send("failed", at: 2, status: "failed")
    let after = try send("after", at: 3, status: "waiting")
    let lane = [before, failed, after]
    #expect(!heldByUnsent(before, in: lane))
    #expect(heldByUnsent(after, in: lane))
    #expect(waitingBehind(failed, in: lane).map(\.id) == [after.id])
}
