import CodyncKit
import SwiftUI
import UIKit

/// Encrypted cloud backups: schedule, run, restore with preview, and the recovery key (proposal 37).
public struct BackupView: View {
    @Environment(BotStore.self) private var store
    @State private var status: BackupStatus?
    @State private var error: String?
    @State private var busy = false
    @State private var selected = ""
    @State private var preview: AccountImportPreview?
    @State private var report: AccountImportReport?
    @State private var resolution = "skip"
    @State private var cwd = ""
    @State private var revealed: BackupKey?
    @State private var recovery = ""
    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader { Text(L10n.tr("Cloud backup")) } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if let status {
                    schedule(status)
                    restore(status)
                    key(status)
                } else if let error {
                    CardSection {
                        Text(error).foregroundStyle(Palette.danger)
                        Button(L10n.tr("Try again")) { Task { await load() } }.buttonStyle(.secondary)
                    }
                } else {
                    CardSection { Spinner() }
                }
            }
        }
        .background(Palette.background)
        .task { cwd = store.hello?.home ?? ""; await load() }
        .codyncDialog("Backup recovery code", isPresented: Binding(get: { revealed != nil }, set: { if !$0 { revealed = nil } }),
            message: revealed.map { "\(L10n.tr($0.notice))\n\n\($0.key)" } ?? "") {
            [DialogAction("Copy code") {
                UIPasteboard.general.string = revealed?.key
                revealed = nil
            }]
        }
    }

    private func schedule(_ status: BackupStatus) -> some View {
        CardSection("Schedule", footer: status.notice) {
            Toggle(L10n.tr("Back up on a schedule"), isOn: Binding(
                get: { status.enabled },
                set: { on in Task { await save(enabled: on) } }))
                .toggleStyle(.codync)
            ValueRow("How often") {
                ChoicePicker(selection: Binding(get: { status.cadence }, set: { value in Task { await save(cadence: value) } }),
                    options: [("daily", "Daily"), ("weekly", "Weekly")])
            }
            if status.cadence == "weekly" {
                ValueRow("Day") {
                    ChoicePicker(selection: Binding(get: { status.weekday }, set: { value in Task { await save(weekday: value) } }),
                        options: (1...7).map { ($0, Self.weekday($0)) })
                }
            }
            ValueRow("At") {
                ChoicePicker(selection: Binding(get: { status.hour }, set: { value in Task { await save(hour: value) } }),
                    options: (0..<24).map { ($0, String(format: "%02d:00", $0)) })
            }
            if let last = status.lastRunAt {
                Text(L10n.tr("Last backup") + ": " + Date(timeIntervalSince1970: Double(last) / 1000).formatted())
                    .font(.caption).foregroundStyle(Palette.secondary)
            }
            if let next = status.nextRunAt {
                Text(L10n.tr("Next") + ": " + Date(timeIntervalSince1970: Double(next) / 1000).formatted())
                    .font(.caption).foregroundStyle(Palette.secondary)
            }
            if !status.cloudReady {
                Text(L10n.tr("Sign in and keep this computer in your account, with the Codync cloud on, to back it up."))
                    .font(.caption).foregroundStyle(Palette.danger)
            }
            HStack(spacing: 10) {
                Button(busy ? L10n.tr("Working…") : L10n.tr("Back up now")) { Task { await run() } }
                    .buttonStyle(.primary)
                    .disabled(busy || !status.cloudReady)
                Button(L10n.tr("Refresh list")) { Task { await list() } }
                    .buttonStyle(.secondary)
                    .disabled(busy)
            }
            ForEach(status.backups) { record in
                Button {
                    Motion.animate { selected = record.id; preview = nil; report = nil }
                } label: {
                    ValueRow(Date(timeIntervalSince1970: Double(record.createdAt) / 1000).formatted(),
                             value: ByteCountFormatter.string(fromByteCount: record.size, countStyle: .file))
                }
                .buttonStyle(.plain)
            }
            if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
        }
    }

    private func restore(_ status: BackupStatus) -> some View {
        CardSection("Restore", footer: status.restoreNotice) {
            if status.backups.isEmpty {
                Text(L10n.tr("No backups in the cloud yet.")).foregroundStyle(Palette.secondary)
            } else {
                ValueRow("Backup") {
                    ChoicePicker(selection: $selected, options: status.backups.map { record in
                        (record.id, Date(timeIntervalSince1970: Double(record.createdAt) / 1000).formatted())
                    })
                }
                ValueRow("When an item exists here") {
                    SegmentedChoice(selection: $resolution, options: [
                        (id: "skip", label: "Keep what's here"),
                        (id: "keepBoth", label: "Keep both"),
                    ])
                }
                if preview?.sections.contains(where: { $0.section == "bots" && $0.imported > 0 }) == true {
                    TextField("Folder for new bots", text: $cwd, prompt: Text(L10n.tr("An absolute path on this computer")))
                        .textFieldStyle(.plain).plainTextInput()
                }
                HStack(spacing: 10) {
                    Button(L10n.tr("Preview")) { Task { await previewBackup() } }
                        .buttonStyle(.secondary)
                        .disabled(selected.isEmpty || busy)
                    Button(busy ? L10n.tr("Restoring…") : L10n.tr("Restore")) { Task { await restoreBackup() } }
                        .buttonStyle(.primary)
                        .disabled(preview == nil || busy || needsFolder)
                }
                if let preview {
                    ForEach(preview.sections) { section in
                        Text("\(L10n.tr(section.section.capitalized)): \(section.new) \(L10n.tr("new")) · "
                            + "\(section.conflicts) \(L10n.tr("conflicts")) · \(section.same) \(L10n.tr("already here"))")
                            .font(.caption).foregroundStyle(Palette.secondary)
                    }
                }
                if let report {
                    ForEach(report.sections) { section in
                        Text("\(section.imported) \(L10n.tr("imported")) · \(section.skipped) \(L10n.tr("skipped"))")
                            .font(.caption).foregroundStyle(Palette.secondary)
                    }
                    ForEach(Array(report.failed.enumerated()), id: \.offset) { _, failure in
                        Text("\(failure.title): \(failure.error)").font(.caption).foregroundStyle(Palette.danger)
                    }
                }
            }
        }
    }

    private func key(_ status: BackupStatus) -> some View {
        CardSection("Backup key", footer: status.keyFingerprint.map { L10n.tr("Key fingerprint") + ": " + $0 }) {
            Text(L10n.tr("This computer keeps the key. Without it, nobody, not even Codync, can open these backups."))
                .font(.caption).foregroundStyle(Palette.secondary)
            Button(L10n.tr("Show recovery code")) { Task { await reveal() } }.buttonStyle(.secondary)
            TextField(L10n.tr("Recovery code"), text: $recovery, prompt: Text(L10n.tr("Paste the code")))
                .textFieldStyle(.plain).plainTextInput()
            Button(L10n.tr("Use this recovery code")) { Task { await recover() } }
                .buttonStyle(.secondary)
                .disabled(recovery.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || busy)
        }
    }

    private var needsFolder: Bool {
        preview?.sections.contains(where: { $0.section == "bots" && $0.imported > 0 }) == true
            && cwd.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private func load() async {
        do {
            status = try await store.backupStatus()
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func save(enabled: Bool? = nil, cadence: String? = nil, hour: Int? = nil, weekday: Int? = nil) async {
        guard let now = status, !busy else { return }
        busy = true
        do {
            status = try await store.setBackupSchedule(
                enabled: enabled ?? now.enabled, cadence: cadence ?? now.cadence,
                hour: hour ?? now.hour, weekday: weekday ?? now.weekday)
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func run() async {
        busy = true
        do {
            status = try await store.runBackup().status
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func list() async {
        busy = true
        do {
            status = try await store.backupList()
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func previewBackup() async {
        busy = true
        do {
            preview = try await store.previewBackup(id: selected, resolution: resolution, cwd: cwd)
            report = nil
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func restoreBackup() async {
        busy = true
        do {
            report = try await store.restoreBackup(id: selected, resolution: resolution, cwd: cwd)
            preview = nil
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func reveal() async {
        do {
            revealed = try await store.revealBackupKey()
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func recover() async {
        busy = true
        do {
            try await store.recoverBackupKey(recovery.trimmingCharacters(in: .whitespacesAndNewlines))
            recovery = ""
            await load()
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private static func weekday(_ day: Int) -> String {
        ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][max(0, min(6, day - 1))]
    }
}
