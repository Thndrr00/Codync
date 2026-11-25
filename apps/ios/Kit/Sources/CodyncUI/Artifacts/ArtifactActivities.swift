import ActivityKit
import CodyncKit
import Foundation
import os

private let log = Logger(subsystem: "com.pokai.Codync", category: "Artifacts")

/// The Live Activity for an export or a render. It is local: the host has no progress for either yet, so the app sets
/// each phase and ends it when the work is done. An export starts one itself; a render is followed from the bot's
/// activity (`render_video`, `render_storyboard`, `render_gif`).
@MainActor
public final class ArtifactActivities {
    public static let shared = ArtifactActivities()

    private struct Job {
        let id: String
        let kind: ArtifactActivityAttributes.Kind
        let botId: String
        let startedAt: Date
    }

    private var jobs: [String: Job] = [:]
    /// The job each bot shows, so a second export or render replaces the first instead of stacking activities.
    private var byBot: [String: String] = [:]

    private init() {}

    /// Starts an activity for [kind]; nil when Live Activities are off or iOS refuses another one.
    @discardableResult
    public func start(_ kind: ArtifactActivityAttributes.Kind, title: String, botId: String, computerId: ComputerID,
                      link: URL?) -> String? {
        guard BotActivityAttributes.mayStart else { return nil }
        if let old = byBot[botId] { end(old, phase: "Done", progress: 1.0) }
        let attributes = ArtifactActivityAttributes(kind: kind, title: title, botId: botId, computerId: computerId, link: link)
        let phase = kind == .export ? "Reading the HTML" : "Starting the render"
        do {
            let activity = try Activity.request(
                attributes: attributes,
                content: .init(state: .init(phase: phase, progress: kind == .export ? 0.15 : nil, startedAt: .now),
                               staleDate: .now + 20 * 60),
                pushType: nil)
            jobs[activity.id] = Job(id: activity.id, kind: kind, botId: botId, startedAt: .now)
            byBot[botId] = activity.id
            return activity.id
        } catch {
            log.error("Artifact activity not started: \(error.localizedDescription, privacy: .public)")
            return nil
        }
    }

    /// Moves the activity along; no-op when it never started or the user swiped it away.
    public func update(_ id: String?, phase: String, progress: Double?) {
        guard let id, let activity = Self.find(id) else { return }
        let startedAt = jobs[id]?.startedAt ?? .now
        Task.detached {
            await activity.update(.init(state: .init(phase: phase, progress: progress, startedAt: startedAt),
                                        staleDate: .now + 20 * 60))
        }
    }

    /// Ends the activity after the work: it stays on the Lock Screen briefly, then goes.
    public func end(_ id: String?, phase: String, progress: Double? = 1.0) {
        guard let id else { return }
        if let job = jobs.removeValue(forKey: id), byBot[job.botId] == id { byBot[job.botId] = nil }
        guard let activity = Self.find(id) else { return }
        let finished = ArtifactActivityAttributes.ContentState(phase: phase, progress: progress, startedAt: .now, finished: true)
        Task.detached {
            await activity.end(.init(state: finished, staleDate: nil), dismissalPolicy: .after(.now + 8))
        }
    }

    /// Follows a bot: a running `render_video`, `render_storyboard` or `render_gif` gets an activity with its phase and
    /// an estimate from the host's ten-minute cap; the end of the turn ends it.
    public func botUpdated(_ ref: BotReference, bot: Bot) {
        if let id = byBot[ref.botId].flatMap({ jobs[$0] }), id.kind == .render {
            guard bot.isWorking else { end(id.id, phase: "Done"); return }
            let elapsed = Date.now.timeIntervalSince(id.startedAt)
            update(id.id, phase: bot.activity.isEmpty ? "Rendering" : bot.activity,
                   progress: Self.estimate(elapsed))
            return
        }
        guard bot.isWorking, Self.renders(bot.activity) else { return }
        start(.render, title: "Rendering a video", botId: ref.botId, computerId: ref.computerId, link: nil)
    }

    /// The render's time against the host's `MAX_RENDER` (ten minutes), kept below a finished bar while it runs.
    private static func estimate(_ elapsed: TimeInterval) -> Double {
        min(0.95, max(0.05, elapsed / (10 * 60)))
    }

    private static func renders(_ activity: String) -> Bool {
        let text = activity.lowercased()
        return ["render_video", "render_storyboard", "render_gif", "rendering"].contains { text.contains($0) }
    }

    private static func find(_ id: String) -> Activity<ArtifactActivityAttributes>? {
        Activity<ArtifactActivityAttributes>.activities.first { $0.id == id }
    }
}
