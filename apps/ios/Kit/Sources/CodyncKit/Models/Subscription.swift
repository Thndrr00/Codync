import Foundation

/// Codync Cloud on one computer (`subscriptionStatus`). The free default is `plan: local`,
/// `status: localOnly`; nothing else in the app depends on a subscription.
public struct SubscriptionStatus: Codable, Sendable, Equatable {
    public let plan: String
    public let status: String
    public let provider: Provider
    public let hostedComputer: Machine?
    public let limits: Limits
    public let usage: Usage?
    public let periodEnd: Int64?
    public let graceEndsAt: Int64?
    public let keepStoppedUntil: Int64?
    public let plansUrl: String?
    public let manageUrl: String?
    public let actions: Actions
    public let migration: Migration
    public let notice: String
    public let nextStep: String
    public let activity: [Activity]
    public let localNotice: String
    public let billingNotice: String
    public let limitsNotice: String
    public let warning: String?

    public struct Provider: Codable, Sendable, Equatable {
        public let name: String
        public let label: String
        public let available: Bool
        public let notice: String
    }

    public struct Machine: Codable, Sendable, Equatable, Identifiable {
        public let id: String
        public let name: String
        public let state: String
        public let provider: String
        public let address: String?
        public let region: String?
        public let createdAt: Int64?
    }

    public struct Limits: Codable, Sendable, Equatable {
        public let hostedComputers: Int
        public let vcpus: Int
        public let memoryGb: Int
        public let diskGb: Int
        public let cpuHoursPerMonth: Double
        public let storageGb: Double
        public let backupDays: Int
        public let graceDays: Int
        public let keepStoppedDays: Int

        public static let none = Limits(
            hostedComputers: 0, vcpus: 0, memoryGb: 0, diskGb: 0, cpuHoursPerMonth: 0,
            storageGb: 0, backupDays: 0, graceDays: 0, keepStoppedDays: 0)
    }

    public struct Usage: Codable, Sendable, Equatable {
        public let cpuHours: Double
        public let storageGb: Double
        public let hostedComputers: Int
        public let periodStart: Int64?
        public let periodEnd: Int64?
    }

    public struct Actions: Codable, Sendable, Equatable {
        public let canRetry: Bool
        public let canPrepareMigration: Bool
        public let canChoosePlan: Bool
        public let canManageBilling: Bool
    }

    public struct Migration: Codable, Sendable, Equatable {
        public let state: String
        public let exportedAt: Int64?
        public let bundleBytes: Int64
        public let bots: Int
        public let routines: Int
        public let memoryNotes: Int
        public let artifacts: Int
    }

    public struct Activity: Codable, Sendable, Equatable {
        public let at: Int64
        public let action: String
    }
}

/// One line of the plan's allowance, already worded for a row.
public struct SubscriptionRow: Sendable, Equatable {
    public let label: String
    public let value: String
    public let over: Bool
    public init(label: String, value: String, over: Bool) {
        self.label = label
        self.value = value
        self.over = over
    }
}

/// What a managed plan includes and this period used. A free plan has no hosted allowance, so it
/// has no rows; a zero limit is left out rather than shown as "0 of 0".
public func subscriptionRows(_ status: SubscriptionStatus) -> [SubscriptionRow] {
    guard status.plan == "managed" else { return [] }
    let limits = status.limits
    var rows: [SubscriptionRow] = []
    let number = { (value: Double) in value.formatted(.number.precision(.fractionLength(0...1))) }
    if limits.hostedComputers > 0 {
        let used = status.usage?.hostedComputers ?? (status.hostedComputer == nil ? 0 : 1)
        rows.append(SubscriptionRow(
            label: "Hosted computers",
            value: "\(number(Double(used))) \(L10n.tr("of")) \(number(Double(limits.hostedComputers)))",
            over: used > limits.hostedComputers))
    }
    let cpu = status.usage?.cpuHours ?? 0
    if limits.cpuHoursPerMonth > 0 || cpu > 0 {
        let limit = limits.cpuHoursPerMonth
        rows.append(SubscriptionRow(
            label: "CPU this month",
            value: limit > 0
                ? "\(number(cpu)) \(L10n.tr("of")) \(number(limit)) \(L10n.tr("hours"))"
                : "\(number(cpu)) \(L10n.tr("hours"))",
            over: limit > 0 && cpu > limit))
    }
    let storage = status.usage?.storageGb ?? 0
    if limits.storageGb > 0 || storage > 0 {
        rows.append(SubscriptionRow(
            label: "Storage",
            value: limits.storageGb > 0
                ? "\(number(storage)) \(L10n.tr("of")) \(number(limits.storageGb)) GB"
                : "\(number(storage)) GB",
            over: limits.storageGb > 0 && storage > limits.storageGb))
    }
    let machine = [
        limits.vcpus > 0 ? "\(limits.vcpus) vCPU" : "",
        limits.memoryGb > 0 ? "\(limits.memoryGb) GB RAM" : "",
        limits.diskGb > 0 ? "\(limits.diskGb) GB " + L10n.tr("disk") : "",
    ].filter { !$0.isEmpty }.joined(separator: " · ")
    if !machine.isEmpty {
        rows.append(SubscriptionRow(label: "Included computer", value: machine, over: false))
    }
    if limits.backupDays > 0 {
        rows.append(SubscriptionRow(label: "Daily backups", value: "\(limits.backupDays) \(L10n.tr("days"))", over: false))
    }
    return rows
}
