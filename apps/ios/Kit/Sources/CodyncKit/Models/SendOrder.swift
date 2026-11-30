import Foundation

/// A message waiting on this phone behind an earlier one in its lane that did not go
/// (OpenBot triage-17727). Until that message is retried or dismissed, the later one stays held
/// so the person's messages never overtake each other in the chat.
public func heldByUnsent(_ entry: Entry, in lane: [Entry]) -> Bool {
    guard ["waiting", "held"].contains(entry.data.status ?? "") else { return false }
    return lane.contains { earlier in
        earlier.id.hasPrefix("local-") && earlier.botId == entry.botId && earlier.threadId == entry.threadId
            && earlier.data.call == entry.data.call
            && earlier.createdAt < entry.createdAt && earlier.data.status == "failed"
    }
}

/// [entry] and the local messages after it in the same lane, oldest first.
public func waitingBehind(_ entry: Entry, in lane: [Entry]) -> [Entry] {
    lane.filter {
        $0.id.hasPrefix("local-") && $0.botId == entry.botId && $0.threadId == entry.threadId
            && $0.data.call == entry.data.call && $0.createdAt > entry.createdAt
    }
    .sorted { $0.createdAt < $1.createdAt }
}
