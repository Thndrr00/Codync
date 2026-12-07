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
    @State private var previewID: String?
    @State private var report: AccountImportReport?
    @State private var resolution = "skip"
    @State private var cwd = ""
    @State private var revealed: BackupKey?
    @State private var recovery = ""
    /// The backup a second tap deletes.
    @State private var deleting: BackupRecord?
    /// The recovery code proved a backup open, so the wizard may continue.
    @State private var recovered = false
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
        .codyncDialog("Delete this backup?", isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } }),
            message: deleting.map { "\(created($0.createdAt)) · \(bytes($0.size))\n"
                + L10n.tr("The cloud keeps nothing of it afterwards. This cannot be undone.") }) {
            [DialogAction("Delete", destructive: true) {
                guard let record = deleting else { return }
                Task { await remove(record) }
            }]
        }
    }

    /// Where the restore wizard stands: a missing key comes first, then the preview, then the restore.
    private var step: RestoreStep {
        status?.restoreStep(selected: selected, previewed: previewID) ?? (selected.isEmpty ? .choose : .key)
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
            if let failure = status.failure {
                Text(L10n.tr("The last backup failed") + ": " + failure.reason)
                    .font(.caption).foregroundStyle(Palette.danger)
                Text(failure.retryAt.map { L10n.tr("Trying again") + ": " + Date(timeIntervalSince1970: Double($0) / 1000).formatted() }
                    ?? L10n.tr("Not retried: fix the backup setting first, or back up now."))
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
                HStack(spacing: 10) {
                    Button {
                        Motion.animate { select(record.id) }
                    } label: {
                        ValueRow(created(record.createdAt), value: record.sizeText)
                    }
                    .buttonStyle(.plain)
                    IconButton("Delete this backup", systemImage: "trash") { deleting = record }
                        .disabled(busy)
                }
            }
            if let error { Text(error).font(.caption).foregroundStyle(Palette.danger) }
        }
    }

    private func restore(_ status: BackupStatus) -> some View {
        CardSection("Restore", footer: status.restoreNotice) {
            if status.backups.isEmpty {
                Text(L10n.tr("No backups in the cloud yet.")).foregroundStyle(Palette.secondary)
                Button(L10n.tr("Show backups in the cloud")) { Task { await list() } }
                    .buttonStyle(.secondary)
                    .disabled(busy)
            } else {
                ValueRow("Backup") {
                    ChoicePicker(selection: Binding(get: { selected }, set: { value in Motion.animate { select(value) } }),
                        options: status.backups.map { record in (id: record.id, label: created(record.createdAt)) })
                }
                switch step {
                case .key:
                    keyStep
                case .preview, .restore:
                    ValueRow("When an item exists here") {
                        SegmentedChoice(selection: $resolution, options: [
                            (id: "skip", label: "Keep what's here"),
                            (id: "keepBoth", label: "Keep both"),
                        ])
                    }
                    if step == .restore, preview?.sections.contains(where: { $0.section == "bots" && $0.imported > 0 }) == true {
                        TextField("Folder for new bots", text: $cwd, prompt: Text(L10n.tr("An absolute path on this computer")))
                            .textFieldStyle(.plain).plainTextInput()
                    }
                case .choose:
                    EmptyView()
                }
                HStack(spacing: 10) {
                    Button(L10n.tr("Preview")) { Task { await previewBackup() } }
                        .buttonStyle(.secondary)
                        .disabled(step != .preview || busy)
                    Button(busy ? L10n.tr("Restoring…") : L10n.tr("Restore")) { Task { await restoreBackup() } }
                        .buttonStyle(.primary)
                        .disabled(step != .restore || busy || needsFolder)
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

    /// The restore wizard's first step when this computer has no key: the recovery code it kept.
    private var keyStep: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(L10n.tr("This computer needs your backup key before it can restore."))
                .foregroundStyle(Palette.attention)
            Text(L10n.tr("Paste the recovery code you kept; without it, nobody, not even Codync, can open these backups."))
                .font(.caption).foregroundStyle(Palette.secondary)
            TextField(L10n.tr("Recovery code"), text: $recovery, prompt: Text(L10n.tr("Paste the code")))
                .textFieldStyle(.plain).plainTextInput()
            Button(L10n.tr("Use this recovery code")) { Task { await recover() } }
                .buttonStyle(.secondary)
                .disabled(recovery.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || busy)
            if recovered {
                Text(L10n.tr("Key saved. You can preview the backup now."))
                    .font(.caption).foregroundStyle(Palette.secondary)
            }
        }
    }

    private func key(_ status: BackupStatus) -> some View {
        CardSection("Backup key", footer: status.keyFingerprint.map { L10n.tr("Key fingerprint") + ": " + $0 }) {
            Text(L10n.tr("This computer keeps the key. Without it, nobody, not even Codync, can open these backups."))
                .font(.caption).foregroundStyle(Palette.secondary)
            if status.keyFingerprint == nil {
                Text(L10n.tr("No backup key on this computer yet. Back up once here, or enter the recovery code below."))
                    .font(.caption).foregroundStyle(Palette.attention)
            }
            Button(L10n.tr("Show recovery code")) { Task { await reveal() } }.buttonStyle(.secondary)
            TextField(L10n.tr("Recovery code"), text: $recovery, prompt: Text(L10n.tr("Paste the code")))
                .textFieldStyle(.plain).plainTextInput()
            Button(L10n.tr("Use this recovery code")) { Task { await recover() } }
                .buttonStyle(.secondary)
                .disabled(recovery.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || busy)
            if recovered {
                Text(L10n.tr("The code opens your latest backup."))
                    .font(.caption).foregroundStyle(Palette.secondary)
            }
        }
    }

    private var needsFolder: Bool {
        step == .restore && preview?.sections.contains(where: { $0.section == "bots" && $0.imported > 0 }) == true
            && cwd.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    /// Picks a backup: its old preview and report belong to another one.
    private func select(_ id: String) {
        selected = id
        preview = nil
        previewID = nil
        report = nil
    }

    private func created(_ at: Int64) -> String {
        Date(timeIntervalSince1970: Double(at) / 1000).formatted()
    }

    private func bytes(_ size: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: size, countStyle: .file)
    }

    private func load() async {
        do {
            let loaded = try await store.backupStatus()
            status = loaded
            // A key is on file now: an earlier step's "code opens it" note no longer applies.
            if loaded.keyFingerprint != nil { recovered = false }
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
            previewID = selected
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
            previewID = nil
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        busy = false
    }

    private func remove(_ record: BackupRecord) async {
        busy = true
        deleting = nil
        do {
            status = try await store.deleteBackup(record.id)
            if selected == record.id { select("") }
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
        recovered = false
        do {
            let answer = try await store.recoverBackupKey(recovery.trimmingCharacters(in: .whitespacesAndNewlines))
            recovered = answer.checked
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
