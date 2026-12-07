import CodyncKit
import Foundation
import Testing

@Suite("Cross-device state")
struct SyncedStateTests {
    @Test("quiet windows wrap midnight and equal ends turn them off")
    func quietWindows() {
        #expect(inQuietHours(start: 22 * 60, end: 8 * 60, minute: 23 * 60))
        #expect(inQuietHours(start: 22 * 60, end: 8 * 60, minute: 7 * 60 + 59))
        #expect(!inQuietHours(start: 22 * 60, end: 8 * 60, minute: 8 * 60))
        #expect(!inQuietHours(start: nil, end: 8 * 60, minute: 2 * 60))
        #expect(!inQuietHours(start: 9 * 60, end: 9 * 60, minute: 9 * 60))
    }

    @Test("a synced draft decodes the host's camelCase payload")
    func syncedChatDecodes() throws {
        let json = #"{"botId":"b1","draft":"hello","draftRev":2,"draftAt":1,"draftDevice":"phone","lastReadSeq":4,"scrollAnchor":{"seq":4,"ratio":0.25},"readAt":2}"#
        let chat = try JSONDecoder().decode(SyncedChat.self, from: Data(json.utf8))
        #expect(chat.draft == "hello")
        #expect(chat.draftRev == 2)
        #expect(chat.scrollAnchor?.ratio == 0.25)
    }

    @Test("a routine's Live Activity keeps its progress across a status push")
    func routineProgressRoundTrips() throws {
        let state = BotActivityAttributes.ContentState(status: "working", activity: "", startedAt: nil,
                                                       routine: true, progress: 0.55)
        let data = try JSONEncoder().encode(state)
        let decoded = try JSONDecoder().decode(BotActivityAttributes.ContentState.self, from: data)
        #expect(decoded.routine == true)
        #expect(decoded.progress == 0.55)
    }

    @Test("a routine's per-step progress survives a push update")
    func routineStepRoundTrips() throws {
        let state = BotActivityAttributes.ContentState(status: "working", activity: "", startedAt: nil,
                                                       routine: true, progress: 0.5, step: 2, steps: 4)
        let data = try JSONEncoder().encode(state)
        let decoded = try JSONDecoder().decode(BotActivityAttributes.ContentState.self, from: data)
        #expect(decoded.step == 2)
        #expect(decoded.steps == 4)
        #expect(decoded.progress == 0.5)
    }

    @Test("a host step payload decodes the run's steps and its cancellation mark")
    func runStepAndCancellationDecode() throws {
        let step = #"{"index":2,"total":4,"label":"Run the tests"}"#
        let decoded = try JSONDecoder().decode(RunStep.self, from: Data(step.utf8))
        #expect(decoded.index == 2)
        #expect(decoded.total == 4)
        #expect(decoded.label == "Run the tests")
        let run = #"{"id":"r","routineId":"x","botId":"b","status":"running","createdAt":1,"step":{"index":2,"total":4,"label":""},"cancelled":false}"#
        let decodedRun = try JSONDecoder().decode(RoutineRun.self, from: Data(run.utf8))
        #expect(decodedRun.step?.index == 2)
        #expect(decodedRun.cancelled == false)
        #expect(decodedRun.isActive)
    }

    @Test("a notification's approve and reject actions pick the card's own option")
    func notificationActions() throws {
        let json = #"{"entryId":"e1","options":[{"optionId":"a","name":"Allow","kind":"allow_once"},{"optionId":"d","name":"Deny","kind":"reject_once"}]}"#
        let approval = try JSONDecoder().decode(PushApproval.self, from: Data(json.utf8))
        #expect(approval.option(for: "approveRequest")?.optionId == "a")
        #expect(approval.option(for: "rejectRequest")?.optionId == "d")
        #expect(approval.option(for: "openConversation") == nil)
    }

    @Test("a notification never answers an always-allow option on its own")
    func notificationActionsSkipAlwaysOptions() throws {
        let json = #"{"entryId":"e1","options":[{"optionId":"aa","name":"Always allow","kind":"allow_always"},{"optionId":"ra","name":"Always reject","kind":"reject_always"}]}"#
        let approval = try JSONDecoder().decode(PushApproval.self, from: Data(json.utf8))
        #expect(approval.option(for: "approveRequest") == nil, "always allow needs its rule shown first")
        #expect(approval.option(for: "rejectRequest") == nil)
        let both = #"{"entryId":"e1","options":[{"optionId":"aa","name":"Always allow","kind":"allow_always"},{"optionId":"a","name":"Allow","kind":"allow_once"}]}"#
        let mixed = try JSONDecoder().decode(PushApproval.self, from: Data(both.utf8))
        #expect(mixed.option(for: "approveRequest")?.optionId == "a", "the one-shot option is the one Approve answers")
    }

    @Test("a notification rule decodes by its host event and channel names")
    func notificationRuleDecodes() throws {
        let json = #"{"id":"r1","botId":"b1","event":"needsInput","channel":"off","quietStart":1320,"quietEnd":480,"enabled":true}"#
        let rule = try JSONDecoder().decode(NotificationRule.self, from: Data(json.utf8))
        #expect(rule.event == .needsInput)
        #expect(rule.channel == .off)
        #expect(inQuietHours(start: rule.quietStart, end: rule.quietEnd, minute: 1380))
    }
}
