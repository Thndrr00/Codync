import Foundation

public struct Routine: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var botId: String
    public var name: String
    public var instruction: String
    public var triggers: [RoutineTrigger]
    public var enabled: Bool
    public var createdAt: Int64
    public var updatedAt: Int64
    public var triggerDescriptions: [String]
    public var nextRunAt: Int64?
    public var timeoutSeconds: Int?
    public var lastError: String?
    /// What a due occurrence that could not run follows: `skip` or `runOnce` (older hosts send nothing).
    public var missedPolicy: String?
    /// What a run that would pass the bot's daily token limit follows: `wait` or `skip` (older hosts send nothing).
    public var limitPolicy: String?

    /// A timeout as typed, in words: whole hours, else whole minutes, else seconds; anything else as typed.
    public static func timeoutText(_ text: String) -> String {
        guard let seconds = Int(text), seconds >= 0 else { return "\(text)s" }
        let unit: Duration.UnitsFormatStyle.Unit
        if seconds > 0, seconds % 3600 == 0 {
            unit = .hours
        } else if seconds > 0, seconds % 60 == 0 {
            unit = .minutes
        } else {
            unit = .seconds
        }
        return Duration.seconds(seconds).formatted(.units(allowed: [unit], width: .wide))
    }
}

public struct RoutineTrigger: Codable, Hashable, Sendable {
    public var type: String
    public var seconds: Int64?
    public var at: Int64?
    public var expression: String?
    public var timeZone: String?
    public var source: String?
    public var event: String?
    public var filters: [String: String]?
    /// `watch` triggers: `files` or `url`, the path or URL, and how often it's checked.
    public var kind: String?
    public var target: String?
    public var everyMinutes: Int64?

    public init(type: String, seconds: Int64? = nil, at: Int64? = nil, expression: String? = nil, timeZone: String? = nil) {
        self.type = type
        self.seconds = seconds
        self.at = at
        self.expression = expression
        self.timeZone = timeZone
    }
}

/// Occurrences that came due and did not run; `count` is how many.
public struct RoutineRunMissed: Codable, Hashable, Sendable {
    public var count: Int
    public var until: Int64?
}

/// A run's measured progress through its steps, for the Live Activity's per-step bar.
public struct RunStep: Codable, Hashable, Sendable {
    /// Steps finished (or under way), 0-based.
    public var index: Int
    /// How many steps the run expects; 0 when it can't tell yet.
    public var total: Int
    /// A short label of what the step is, or empty.
    public var label: String?
}

public struct RoutineRun: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var routineId: String
    public var botId: String
    public var status: String
    public var createdAt: Int64
    public var finishedAt: Int64?
    public var detail: String?
    /// A retry of a run that failed before acting waits until then.
    public var notBefore: Int64?
    /// The occurrence this run stands for, when its schedule named one.
    public var scheduledFor: Int64?
    /// Occurrences that came due and did not run (older hosts send nothing).
    public var missed: RoutineRunMissed?
    /// A run holds the bot's turn and it is asking a question: it waits on the user.
    public var needsAttention: Bool?
    /// How many different routines share this run's minute; more than one is a conflict.
    public var conflict: Int?
    /// The step this run is on, as its Live Activity shows it.
    public var step: RunStep?
    /// The person stopped this run: its outcome is a cancellation.
    public var cancelled: Bool?
    public var isActive: Bool { ["pending", "starting", "running", "recovering"].contains(status) }

    /// A run's status in the routines list; a waiting retry says when it goes, a skipped run why.
    public var label: String {
        let missedSuffix = self.missed.map { $0.count > 0 ? " · \($0.count) missed" : "" } ?? ""
        switch status {
        case "pending":
            if let at = notBefore {
                let date = Date(milliseconds: at)
                return date > .now ? "Retrying at \(date.formatted(date: .omitted, time: .shortened))" : "Retrying"
            }
            return "Queued"
        case "starting": return "Starting"
        case "running": return needsAttention == true ? "Waiting on you" : "Running"
        case "recovering": return "Resuming after restart"
        case "failed": return "Failed\(missedSuffix)"
        case "interrupted": return "Interrupted\(missedSuffix)"
        case "cancelled":
            // A cancelled run that stands for a due occurrence is a skipped one; the rest just stopped.
            return scheduledFor != nil || missed != nil ? "Skipped\(missedSuffix)" : "Cancelled"
        default: return status.capitalized
        }
    }
}

public struct RoutineListing: Codable, Sendable {
    public var routines: [Routine]
    public var runs: [RoutineRun]
}

/// `routineCalendar {botId, from, to}`: the runs in the window plus the clock occurrences still to
/// come. The host returns both lists; `entries` merges them so a run and its occurrence are one row.
public struct RoutineCalendar: Codable, Sendable {
    public struct Scheduled: Codable, Hashable, Sendable {
        public var routineId: String
        public var at: Int64
        public var conflict: Int?
    }

    public struct Entry: Identifiable, Hashable, Sendable {
        public var id: String
        public var routineId: String
        public var name: String
        public var at: Int64
        public var status: String
        public var runId: String?
        public var isRun: Bool
        /// Different routines at this minute; more than one is a conflict.
        public var conflict: Int
    }

    public var routines: [Routine]
    public var runs: [RoutineRun]
    public var scheduled: [Scheduled]

    /// One row per occurrence: a run stands for its scheduled moment when it has one.
    public func entries() -> [Entry] {
        let names = Dictionary(uniqueKeysWithValues: routines.map { ($0.id, $0.name) })
        var byKey: [String: Entry] = [:]
        for run in runs {
            let at = run.scheduledFor ?? run.createdAt
            let key = "\(run.routineId)-\(at)"
            byKey[key] = Entry(
                id: run.id,
                routineId: run.routineId,
                name: names[run.routineId] ?? run.routineId,
                at: at,
                status: run.label,
                runId: run.id,
                isRun: true,
                conflict: run.conflict ?? 1
            )
        }
        for scheduled in scheduled {
            let key = "\(scheduled.routineId)-\(scheduled.at)"
            if byKey[key] != nil { continue }
            byKey[key] = Entry(
                id: key,
                routineId: scheduled.routineId,
                name: names[scheduled.routineId] ?? scheduled.routineId,
                at: scheduled.at,
                status: "Scheduled",
                runId: nil,
                isRun: false,
                conflict: scheduled.conflict ?? 1
            )
        }
        return byKey.values.sorted { $0.at == $1.at ? $0.name < $1.name : $0.at < $1.at }
    }
}

/// A routine's webhook: `url` is public through the Codync cloud (nil while the cloud is off),
/// `localUrl` works on the host itself.
public struct RoutineWebhook: Codable, Sendable, Equatable {
    public var url: String?
    public var localUrl: String
    public var key: String
    public var connected: Bool
}

extension HostClient {
    public func routines(botId: String) async throws -> RoutineListing {
        struct Body: Encodable { let botId: String }
        return try await call("routines", Body(botId: botId))
    }

    /// The bot's runs and clock occurrences between two Unix millisecond instants.
    public func routineCalendar(botId: String, from: Int64, to: Int64) async throws -> RoutineCalendar {
        struct Body: Encodable { let botId: String; let from: Int64; let to: Int64 }
        return try await call("routineCalendar", Body(botId: botId, from: from, to: to))
    }

    public func routineAction(_ method: String, botId: String, id: String, enabled: Bool? = nil) async throws {
        struct Body: Encodable { let botId: String; let id: String; let enabled: Bool? }
        let _: Empty = try await call(method, Body(botId: botId, id: id, enabled: enabled))
    }

    /// Runs a failed run's work again, with the event it had.
    public func retryRoutineRun(botId: String, runId: String) async throws {
        struct Body: Encodable { let botId: String; let runId: String }
        let _: Empty = try await call("retryRoutineRun", Body(botId: botId, runId: runId))
    }

    /// Stops one run: a queued run at once, a running one by its bot's Stop. An empty `runId`
    /// stops the bot's active run (the Live Activity's only handle).
    public func cancelRoutineRun(botId: String, runId: String = "") async throws {
        struct Body: Encodable { let botId: String; let runId: String }
        let _: Empty = try await call("cancelRoutineRun", Body(botId: botId, runId: runId))
    }

    /// `rotate` replaces the key first; senders using the old one stop working.
    public func routineWebhook(botId: String, id: String, rotate: Bool = false) async throws -> RoutineWebhook {
        struct Body: Encodable { let botId: String; let id: String; let rotate: Bool }
        return try await call("routineWebhook", Body(botId: botId, id: id, rotate: rotate))
    }
}

extension HostClient {
    public func saveRoutine(botId: String, id: String?, name: String, instruction: String,
                            triggers: [RoutineTrigger], timeoutSeconds: Int,
                            missedPolicy: String? = nil, limitPolicy: String? = nil) async throws -> Routine {
        struct Body: Encodable {
            let botId: String
            let id: String?
            let name: String
            let instruction: String
            let triggers: [RoutineTrigger]
            let timeoutSeconds: Int
            let missedPolicy: String?
            let limitPolicy: String?
        }
        struct Response: Decodable { let routine: Routine }
        let response: Response = try await call("saveRoutine", Body(botId: botId, id: id, name: name,
            instruction: instruction, triggers: triggers, timeoutSeconds: timeoutSeconds,
            missedPolicy: missedPolicy, limitPolicy: limitPolicy))
        return response.routine
    }
}
