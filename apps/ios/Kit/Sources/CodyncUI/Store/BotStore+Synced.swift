import CodyncKit
import Foundation
import os

private let syncLog = Logger(subsystem: "com.pokai.Codync", category: "BotStore")

/// Synced drafts and reading positions, the offline queue, and the small notification/rule
/// surfaces every client shares. The host is the only owner of the shared state.
extension BotStore {
    // MARK: shared chats

    /// Loads every device's drafts and reading positions, then replays work written offline.
    func loadSyncedState() async {
        guard !retired, let live else { return }
        do {
            let state = try await live.syncState()
            for value in state.chats { applySyncedChat(value.chat, latestSeq: value.latestSeq) }
            // Text typed here while away is newer than what just arrived.
            for (botId, text) in composerDrafts where syncedChats[botId]?.draft != text {
                draftChanged(botId)
            }
        } catch {
            if (error as? HostError)?.isTransient != true { syncLog.error("sync state failed: \(error.localizedDescription)") }
        }
        await flushOffline()
    }

    func applySyncedChat(_ chat: SyncedChat, latestSeq: Int64) {
        syncedChats[chat.botId] = chat
        let local = composerDrafts[chat.botId] ?? ""
        if local.isEmpty {
            if !chat.draft.isEmpty {
                composerDrafts[chat.botId] = chat.draft
                persistComposerDrafts()
            }
        } else if local != chat.draft {
            draftConflicts[chat.botId] = (local, chat)
        }
        if let anchor = chat.scrollAnchor, chat.lastReadSeq < latestSeq, readingAnchors[chat.botId] == nil {
            readingAnchors[chat.botId] = anchor
        }
    }

    /// Keeps the draft on the host after a pause in typing. A phone that stays offline keeps
    /// the text in its own composer until `loadSyncedState` runs on the next connection.
    func draftChanged(_ botId: String) {
        guard !retired else { return }
        draftSyncTasks[botId]?.cancel()
        draftSyncTasks[botId] = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(700))
            guard !Task.isCancelled, let self, let live = self.live else { return }
            let text = self.composerDrafts[botId] ?? ""
            do {
                let answer = try await live.saveSyncedDraft(botId: botId, draft: text, baseRev: self.syncedChats[botId]?.draftRev ?? 0)
                if answer.saved {
                    self.syncedChats[botId] = answer.state.chat
                    self.draftConflicts[botId] = nil
                } else if text != answer.state.chat.draft {
                    self.draftConflicts[botId] = (text, answer.state.chat)
                }
            } catch let error as HostError where error.isTransient {
                // Keep the edit in the offline queue so a relaunch before reconnecting still sends it.
                self.queueOffline(OfflineOperation(id: "draft:\(botId)", kind: "draft", botId: botId,
                                                 baseRev: self.syncedChats[botId]?.draftRev ?? 0, draft: text))
            } catch {
                syncLog.error("draft save failed: \(error.localizedDescription)")
            }
        }
    }

    /// Resolves a draft another device changed: keep the local text or take theirs.
    func resolveDraftConflict(_ botId: String, keepMine: Bool) async {
        guard let conflict = draftConflicts[botId] else { return }
        if !keepMine {
            composerDrafts[botId] = conflict.remote.draft
            persistComposerDrafts()
        }
        do {
            if let chat = try await withLink({ try await $0.resolveDraftConflict(botId: botId, keepMine: keepMine, draft: conflict.local) }) {
                syncedChats[botId] = chat
            }
            draftConflicts[botId] = nil
        } catch {
            lastError = error.localizedDescription
        }
    }

    /// The one-shot position a transcript restores, then its own scrolling takes over.
    func takeReadingAnchor(_ botId: String) -> ScrollAnchor? {
        defer { readingAnchors[botId] = nil }
        return readingAnchors.removeValue(forKey: botId)
    }

    /// Saves where this phone is reading; a fraction survives different screen sizes.
    func saveReadingPosition(_ botId: String, ratio: Double) {
        guard !retired, let seq = entries[botId]?.last(where: { $0.kind != "notice" })?.seq ?? syncedChats[botId]?.lastReadSeq else { return }
        if live == nil {
            queueOffline(OfflineOperation(id: "reading:\(botId)", kind: "reading", botId: botId,
                                          baseRev: seq, ratio: ratio))
            return
        }
        readingSyncTasks[botId]?.cancel()
        readingSyncTasks[botId] = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(1_200))
            guard !Task.isCancelled, let self else { return }
            guard let live = self.live else {
                // The host gets the position on reconnect; the same seq makes the replay safe.
                self.queueOffline(OfflineOperation(id: "reading:\(botId):\(seq)", kind: "reading", botId: botId,
                                                   baseRev: max(0, seq), ratio: ratio))
                return
            }
            do {
                let state = try await live.saveReadingPosition(botId: botId, seq: max(0, seq), anchor: ScrollAnchor(seq: seq, ratio: ratio))
                self.syncedChats[botId] = state.chat
            } catch {
                // The next scroll or reconnect saves again.
            }
        }
    }

    /// Saves a routine, or keeps it for the next connection. The host maps the nonce to one
    /// routine id, so a replay never makes a second copy.
    func saveRoutineOrQueue(botId: String, id: String?, name: String, instruction: String,
                            schedule: RoutineScheduleDraft, timeoutSeconds: String,
                            missedPolicy: String?, limitPolicy: String?) async throws -> Routine {
        do {
            return try await withLink {
                try await $0.saveRoutine(botId: botId, id: id, name: name, instruction: instruction,
                                         schedule: schedule, timeoutSeconds: timeoutSeconds,
                                         missedPolicy: missedPolicy, limitPolicy: limitPolicy)
            }
        } catch let error as HostError where error.isTransient {
            let nonce = UUID().uuidString
            let scheduleSample = try? JSONDecoder().decode(JSONSample.self, from: JSONEncoder().encode(schedule))
            let body = JSONSample.object([
                "botId": .string(botId),
                "id": id.map { .string($0) } ?? .null,
                "name": .string(name),
                "instruction": .string(instruction),
                "schedule": scheduleSample ?? .null,
                "timeoutSeconds": .string(timeoutSeconds),
                "missedPolicy": missedPolicy.map { .string($0) } ?? .null,
                "limitPolicy": limitPolicy.map { .string($0) } ?? .null,
                "clientNonce": .string(nonce),
            ])
            queueOffline(OfflineOperation(id: "routine:\(nonce)", kind: "routine", botId: botId, clientNonce: nonce,
                                          routineName: name, routine: body))
            let now = Int64(Date().timeIntervalSince1970 * 1000)
            let saved = JSONSample.object([
                "id": .string("offline-\(nonce)"), "botId": .string(botId), "name": .string(name),
                "instruction": .string(instruction), "triggers": .array([]), "enabled": .bool(true),
                "createdAt": .int(Int(now)), "updatedAt": .int(Int(now)), "triggerDescriptions": .array([]),
            ])
            return try JSONDecoder().decode(Routine.self, from: JSONEncoder().encode(saved))
        }
    }

    // MARK: offline queue

    private func persistOffline() {
        var all = storage.offlineOperations
        all[computer.id] = offlineOperations
        storage.offlineOperations = all
    }

    /// Adds an operation written while the computer was unreachable, once per id. A draft
    /// or reading position keeps only its newest text or place.
    func queueOffline(_ operation: OfflineOperation) {
        if operation.kind == "draft" || operation.kind == "reading" {
            offlineOperations.removeAll { $0.id == operation.id }
        } else {
            guard !offlineOperations.contains(where: { $0.id == operation.id }) else { return }
        }
        offlineOperations.append(operation)
        persistOffline()
    }

    /// Reconciles the queue with the computer and replays only what it hasn't seen.
    func flushOffline() async {
        guard !offlineOperations.isEmpty, let live else { return }
        let operations = offlineOperations
        do {
            let answer = try await live.offlineReconcile(operations)
            for result in answer.results {
                guard let operation = offlineOperations.first(where: { $0.id == result.id }) else { continue }
                switch result.status {
                case "applied":
                    offlineOperations.removeAll { $0.id == operation.id }
                    if operation.kind == "message", let nonce = operation.clientNonce {
                        markLocal(nonce: nonce, botId: operation.botId, status: "delivering")
                    }
                case "conflict":
                    if operation.kind == "draft",
                       let remote = try? await live.syncState(botId: operation.botId).chats.first?.chat {
                        syncedChats[operation.botId] = remote
                        draftConflicts[operation.botId] = (operation.draft ?? "", remote)
                        offlineOperations.removeAll { $0.id == operation.id }
                    } else {
                        lastError = conflictText(operation, result)
                    }
                default:
                    await replay(operation, with: live)
                    offlineOperations.removeAll { $0.id == operation.id }
                }
            }
            persistOffline()
        } catch {
            if (error as? HostError)?.isTransient != true { lastError = error.localizedDescription }
        }
    }

    private func conflictText(_ operation: OfflineOperation, _ result: OfflineResult) -> String {
        let reason = result.result?.objectValue?["reason"]?.stringValue
        return reason ?? "A queued \(operation.kind) changed on the computer. Open the chat to review it."
    }

    private func replay(_ operation: OfflineOperation, with client: HostClient) async {
        switch operation.kind {
        case "message":
            if let nonce = operation.clientNonce, let text = operation.text {
                _ = try? await client.send(botId: operation.botId, text: text, clientNonce: nonce, replyTo: operation.replyTo)
            }
        case "approval":
            try? await client.respondPermission(entryId: operation.entryId ?? "", optionId: operation.optionId)
        case "routine":
            if let body = operation.routine { _ = try? await client.saveRoutineBody(body) }
        case "draft":
            if let text = operation.draft {
                _ = try? await client.saveSyncedDraft(botId: operation.botId, draft: text, baseRev: operation.baseRev ?? 0)
            }
        case "reading":
            if let seq = operation.baseRev, let ratio = operation.ratio {
                _ = try? await client.saveReadingPosition(botId: operation.botId, seq: seq,
                                                          anchor: ScrollAnchor(seq: seq, ratio: ratio))
            }
        default:
            break
        }
    }

    /// Drops a queued operation the person no longer wants.
    func discardOffline(_ id: String) {
        offlineOperations.removeAll { $0.id == id }
        persistOffline()
    }

    /// Answers a card from a notification's button, even when its chat was never opened.
    /// Public because the app target's notification delegate calls it.
    public func answerNotification(entryId: String, optionId: String) {
        Task {
            do {
                try await withLink { try await $0.respondPermission(entryId: entryId, optionId: optionId) }
            } catch let error as HostError where error.isTransient {
                queueOffline(OfflineOperation(id: "approval:\(entryId):\(optionId)", kind: "approval", botId: "",
                                              entryId: entryId, optionId: optionId))
            } catch {
                lastError = error.localizedDescription
            }
        }
    }

    // MARK: notification rules and search

    func notificationView() async -> NotificationView? {
        try? await withLink { try await $0.notificationRules() }
    }

    func saveNotificationSettings(_ settings: NotificationSettings) async -> NotificationView? {
        try? await withLink { try await $0.setNotificationRules(settings) }
    }

    /// Saves one device's override; empty fields keep the shared rules' value.
    func setDeviceNotificationRule(_ rule: DeviceNotificationRule) async -> NotificationView? {
        try? await withLink { try await $0.setDeviceNotificationRule(rule) }
    }

    /// Forgets a device's override; it follows the shared rules again.
    func clearDeviceNotificationRule(device: String) async -> NotificationView? {
        try? await withLink { try await $0.clearDeviceNotificationRule(device: device) }
    }

    func globalSearch(_ query: String) async -> GlobalSearchResults? {
        try? await withLink { try await $0.globalSearch(query) }
    }
}

private extension JSONSample {
    var objectValue: [String: JSONSample]? {
        if case let .object(fields) = self { return fields }
        return nil
    }
    var stringValue: String? {
        if case let .string(value) = self { return value }
        return nil
    }
}
