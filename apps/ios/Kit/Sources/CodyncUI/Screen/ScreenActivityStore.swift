import CodyncKit
import Foundation
import Observation

/// The computer activity trail beside the screen: the host's bounded rows for one bot, newest
/// first, shown a page at a time so a long history stays light on the phone.
@MainActor @Observable
final class ScreenActivityStore {
    /// Rows per page; the host retains at most 1,000 per bot.
    static let pageSize = 50

    private(set) var items: [ComputerActivity] = []
    private(set) var shown = 0
    private(set) var loading = false
    private(set) var error: String?

    private var requested = 0
    private var bot: String?

    init() {}

    /// The rows on the current page, newest first.
    var visible: [ComputerActivity] { Array(items.prefix(shown)) }
    var hasMore: Bool { shown < items.count }

    /// Reads the trail for `botId` and keeps the page on its newest rows; another bot starts over.
    func load(botId: String, client: HostClient) async {
        if bot != botId {
            bot = botId
            items = []
            shown = Self.pageSize
        }
        requested += 1
        let asked = requested
        loading = true
        error = nil
        defer { if asked == requested { loading = false } }
        struct Body: Encodable { let botId: String }
        do {
            let page: ComputerActivityPage = try await client.call("listComputerActivity", Body(botId: botId))
            guard asked == requested else { return }
            items = page.items
            shown = min(max(shown, Self.pageSize), items.count)
        } catch is CancellationError {
            // The sheet closed or a newer load replaced this one.
        } catch {
            if asked == requested { self.error = error.localizedDescription }
        }
    }

    /// Reveals the next page of rows already read from the host.
    func showMore() {
        shown = min(shown + Self.pageSize, items.count)
    }
}
