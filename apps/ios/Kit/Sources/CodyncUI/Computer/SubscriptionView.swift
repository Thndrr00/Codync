import CodyncKit
import Foundation
import SwiftUI

/// Codync Cloud on one computer: the plan, the hosted computer, its limits and the move off this
/// computer. The free state is not an error; every row below keeps working without a subscription.
public struct SubscriptionView: View {
    @Environment(BotStore.self) private var store
    @Environment(\.openURL) private var openURL
    @State private var data: SubscriptionStatus?
    @State private var error: String?
    @State private var actionError: String?
    @State private var loading = true
    @State private var busy = false
    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader { Text(L10n.tr("Codync Cloud")) } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
                    .accessibilityHint(L10n.tr("Reads the plan again from Codync."))
            }
            CardForm {
                if loading {
                    CardSection { Spinner() }
                } else if let error {
                    CardSection(footer: "This computer keeps working with or without a subscription.") {
                        Text(error).foregroundStyle(Palette.danger)
                        Button(L10n.tr("Try again")) { Task { await load() } }
                            .buttonStyle(.secondary)
                            .accessibilityHint(L10n.tr("Reads the plan again from Codync."))
                    }
                } else if let data {
                    content(data)
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    @ViewBuilder
    private func content(_ data: SubscriptionStatus) -> some View {
        CardSection(footer: data.localNotice) {
            if let warning = data.warning {
                Text(L10n.tr(warning)).foregroundStyle(Palette.danger)
            }
            HStack(alignment: .top, spacing: 10) {
                Image(systemName: icon(data.status))
                    .foregroundStyle(data.status == "failed" ? Palette.danger : Palette.secondary)
                    .frame(minWidth: 22)
                    .accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 3) {
                    Text(L10n.tr(data.notice))
                        .fixedSize(horizontal: false, vertical: true)
                    Text(L10n.tr(data.nextStep))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                    // The state tag sits under the notice at a large text size instead of squeezing it.
                    Text(L10n.tr(stateLabel(data.status)))
                        .font(.caption)
                        .foregroundStyle(data.status == "failed" ? Palette.danger : Palette.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            if data.plan == "managed", !data.provider.available {
                Text(L10n.tr(data.provider.notice))
                    .font(.caption)
                    .foregroundStyle(Palette.warning)
                    .fixedSize(horizontal: false, vertical: true)
            }
            if let computer = data.hostedComputer {
                ValueRow(computer.name) {
                    Text([L10n.tr(machineLabel(computer.state)), computer.address, computer.region]
                        .compactMap { $0 }
                        .joined(separator: " · "))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                }
            }
            ForEach(dates(data), id: \.self) { line in
                Text(line).font(.caption).foregroundStyle(Palette.secondary)
            }
            if let actionError {
                Text(L10n.tr(actionError)).foregroundStyle(Palette.danger)
            }
            if hasActions(data) {
                WrapLayout(spacing: 8) {
                    if data.actions.canChoosePlan, let url = data.plansUrl.flatMap(URL.init(string:)) {
                        Button(data.plan == "managed" ? L10n.tr("Change plan") : L10n.tr("See plans")) { openURL(url) }
                            .buttonStyle(.primary)
                            .accessibilityHint(L10n.tr("Opens the plan page in your browser."))
                    }
                    if data.actions.canManageBilling, let url = data.manageUrl.flatMap(URL.init(string:)) {
                        Button(L10n.tr("Manage billing")) { openURL(url) }
                            .buttonStyle(.secondary)
                            .accessibilityHint(L10n.tr("Opens billing in your browser."))
                    }
                    if data.actions.canRetry {
                        Button(retryLabel(data, busy: busy)) { Task { await retry() } }
                            .buttonStyle(.secondary)
                            .accessibilityHint(L10n.tr("Asks Codync to set up or check the cloud computer."))
                            .disabled(busy)
                    }
                }
            }
        }

        if data.plan == "managed", !subscriptionRows(data).isEmpty {
            CardSection("Plan limits", footer: data.limitsNotice) {
                ForEach(Array(subscriptionRows(data).enumerated()), id: \.offset) { _, row in
                    ValueRow(row.label) {
                        Text(row.value).foregroundStyle(row.over ? Palette.danger : Palette.text).monospacedDigit()
                    }
                }
            }
        }

        if data.migration.state == "ready" {
            CardSection("Moving this computer",
                        footer: "Bots, their settings, routines, memory and artifact metadata; no credentials, folders, conversations or artifact contents.") {
                Text(L10n.tr("Bundle ready: {bots} bots, {routines} routines, {notes} memory notes and {artifacts} artifact records.")
                    .replacingOccurrences(of: "{bots}", with: String(data.migration.bots))
                    .replacingOccurrences(of: "{routines}", with: String(data.migration.routines))
                    .replacingOccurrences(of: "{notes}", with: String(data.migration.memoryNotes))
                    .replacingOccurrences(of: "{artifacts}", with: String(data.migration.artifacts)))
                if let at = data.migration.exportedAt {
                    Text(L10n.tr("Prepared {when}.").replacingOccurrences(of: "{when}", with: date(at)))
                        .font(.caption)
                        .foregroundStyle(Palette.tertiary)
                }
            }
        }

        CardSection("Cloud activity", footer: data.billingNotice) {
            if data.activity.isEmpty {
                Text(L10n.tr("Nothing recorded yet.")).foregroundStyle(Palette.secondary)
            }
            ForEach(Array(data.activity.enumerated()), id: \.offset) { _, event in
                HStack(spacing: 8) {
                    Text(L10n.tr(event.action)).frame(maxWidth: .infinity, alignment: .leading)
                    Text(date(event.at)).font(.caption).foregroundStyle(Palette.tertiary)
                }
            }
        }
    }

    private func dates(_ data: SubscriptionStatus) -> [String] {
        var lines: [String] = []
        if data.status == "pastDue", let at = data.graceEndsAt {
            lines.append(L10n.tr("The cloud computer stops on {date}.").replacingOccurrences(of: "{date}", with: date(at)))
        }
        if let at = data.periodEnd {
            lines.append(L10n.tr("Current period ends {date}.").replacingOccurrences(of: "{date}", with: date(at)))
        }
        if data.status == "canceled", let at = data.keepStoppedUntil {
            lines.append(L10n.tr("Its disk is kept until {date}.").replacingOccurrences(of: "{date}", with: date(at)))
        }
        return lines
    }

    private func hasActions(_ data: SubscriptionStatus) -> Bool {
        (data.actions.canChoosePlan && data.plansUrl != nil)
            || (data.actions.canManageBilling && data.manageUrl != nil)
            || data.actions.canRetry
    }

    /// A provisioning plan with no machine starts it; one with a machine checks it; a failed one retries.
    private func retryLabel(_ data: SubscriptionStatus, busy: Bool) -> String {
        if busy {
            return L10n.tr(data.status == "failed" ? "Trying…" : data.hostedComputer == nil ? "Setting up…" : "Checking…")
        }
        return L10n.tr(data.status == "failed" ? "Try again" : data.hostedComputer == nil ? "Set up now" : "Check again")
    }

    private func date(_ at: Int64) -> String {
        Date(timeIntervalSince1970: Double(at) / 1000).formatted(date: .abbreviated, time: .omitted)
    }

    private func load() async {
        loading = true
        error = nil
        actionError = nil
        do { data = try await store.subscriptionStatus() }
        catch is CancellationError {}
        catch { self.error = error.localizedDescription }
        loading = false
    }

    private func retry() async {
        busy = true
        actionError = nil
        do { data = try await store.retrySubscriptionProvisioning() }
        catch is CancellationError {}
        catch { actionError = error.localizedDescription }
        busy = false
    }

    private func icon(_ state: String) -> String {
        switch state {
        case "active": return "checkmark.circle"
        case "failed": return "exclamationmark.triangle"
        case "pastDue", "canceled": return "clock"
        case "provisioning": return "arrow.clockwise"
        default: return "desktopcomputer"
        }
    }

    private func stateLabel(_ state: String) -> String {
        switch state {
        case "localOnly": return "On its own"
        case "provisioning": return "Being set up"
        case "active": return "Active"
        case "pastDue": return "Payment due"
        case "canceled": return "Ended"
        case "failed": return "Couldn't be set up"
        default: return state
        }
    }

    private func machineLabel(_ state: String) -> String {
        switch state {
        case "provisioning": return "Starting"
        case "running": return "Running"
        case "stopped": return "Stopped"
        case "failed": return "Failed"
        default: return state
        }
    }
}
