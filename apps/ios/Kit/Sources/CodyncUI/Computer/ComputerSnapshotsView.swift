import CodyncKit
import SwiftUI

/// Snapshot the workspace, compare it, and restore only the files a person picks.
struct ComputerSnapshotsView: View {
    let model: ComputerToolsStore
    @State private var label = ""
    @State private var chosen: Set<String> = []
    @State private var keep = ""
    @State private var days = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 8) {
                TextField("Snapshot label", text: $label).fieldBox()
                Button("Take snapshot") {
                    let value = label
                    label = ""
                    Task { await model.createSnapshot(label: value.trimmingCharacters(in: .whitespaces).isEmpty ? "Manual snapshot" : value) }
                }
                .buttonStyle(PrimaryButtonStyle())
                .disabled(model.busy)
            }
            Text("A snapshot skips .git, dependencies and build output, and lives outside the workspace. Restoring first takes a “Before restore” snapshot.")
                .font(.caption).foregroundStyle(Palette.secondary)
            VStack(alignment: .leading, spacing: 8) {
                HStack(spacing: 8) {
                    Text("Retention").font(.caption).foregroundStyle(Palette.secondary)
                    TextField("Newest kept", text: $keep).fieldBox().frame(maxWidth: 110)
                    TextField("Age in days", text: $days).fieldBox().frame(maxWidth: 110)
                    Button("Save") {
                        let newest = Int(keep) ?? model.retention?.keep ?? 60
                        Task { await model.saveRetention(keep: newest, days: Int(days)) }
                    }
                    .buttonStyle(SecondaryButtonStyle())
                    .disabled(model.busy || Int(keep) == nil)
                    Button("Clean up now") { Task { await model.cleanUpSnapshots() } }
                        .buttonStyle(SecondaryButtonStyle())
                        .disabled(model.busy)
                }
                if let retention = model.retention {
                    Text("Keeping the newest \(retention.keep)\(retention.days.map { ", nothing older than \($0) days" } ?? "")")
                        .font(.caption2).foregroundStyle(Palette.tertiary)
                }
            }
            ForEach(model.snapshots) { snapshot in
                HStack(spacing: 8) {
                    Button {
                        chosen = []
                        Task { await model.compareSnapshot(snapshot.id) }
                    } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(snapshot.label.isEmpty ? "Untitled snapshot" : snapshot.label)
                                .font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                            Text("\(computerWhen(snapshot.createdAt)) · \(snapshot.files) file(s) · \(computerByteCount(snapshot.bytes))")
                                .font(.caption2).foregroundStyle(Palette.tertiary)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .buttonStyle(.plain)
                    IconButton("Delete snapshot", systemImage: "trash") { Task { await model.deleteSnapshot(snapshot.id) } }
                }
                .padding(.vertical, 4)
                Hairline()
            }
            if model.snapshots.isEmpty, !model.loading {
                Text("No snapshots yet.").font(.caption).foregroundStyle(Palette.tertiary)
            }
            if let diff = model.diff {
                VStack(alignment: .leading, spacing: 6) {
                    HStack {
                        Text("Changes since this snapshot").font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                        Spacer(minLength: 0)
                        let rows = diff.added.map { ("added", $0) } + diff.modified.map { ("modified", $0) } + diff.deleted.map { ("deleted", $0) }
                        let restorable = rows.filter { $0.0 != "added" }
                        if !restorable.isEmpty {
                            Button("Select restorable") { chosen = Set(restorable.map { $0.1.path }) }
                                .buttonStyle(SecondaryButtonStyle())
                            Button("Restore selected") { Task { await model.restoreSnapshot(paths: Array(chosen)) } }
                                .buttonStyle(PrimaryButtonStyle())
                                .disabled(chosen.isEmpty || model.busy)
                        }
                    }
                    ForEach(diff.added) { row in diffRow("added", row) }
                    ForEach(diff.modified) { row in diffRow("modified", row) }
                    ForEach(diff.deleted) { row in diffRow("deleted", row) }
                    if diff.added.isEmpty, diff.modified.isEmpty, diff.deleted.isEmpty {
                        Text("The workspace matches this snapshot.").font(.caption).foregroundStyle(Palette.tertiary)
                    }
                }
                .padding(12)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
            }
            if model.loading { WaitingRow("Reading snapshots…") }
        }
        .onChange(of: model.retention) {
            syncRetentionFields()
        }
        .task {
            await model.loadSnapshots()
            syncRetentionFields()
        }
    }

    /// Shows the policy the host has, so Save starts from what is in force.
    private func syncRetentionFields() {
        keep = String(model.retention?.keep ?? 60)
        days = model.retention?.days.map { String($0) } ?? ""
    }

    private func diffRow(_ kind: String, _ row: WorkspaceDiffRow) -> some View {
        Button {
            if kind == "added" { return }
            if chosen.contains(row.path) { chosen.remove(row.path) } else { chosen.insert(row.path) }
        } label: {
            HStack(spacing: 8) {
                Image(systemName: kind == "added" ? "minus.circle" : chosen.contains(row.path) ? "checkmark.circle.fill" : "circle")
                    .foregroundStyle(kind == "added" ? Palette.tertiary : chosen.contains(row.path) ? Palette.accentFill : Palette.tertiary)
                Text(row.path).font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                Spacer(minLength: 0)
                Text("\(kind) · \(computerByteCount(row.size))").font(.caption2).foregroundStyle(Palette.tertiary)
            }
        }
        .buttonStyle(.plain)
    }
}
