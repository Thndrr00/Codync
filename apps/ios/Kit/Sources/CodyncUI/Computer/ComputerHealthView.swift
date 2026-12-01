import CodyncKit
import SwiftUI

/// CPU, memory, disk per service, ports, large files and the reviewed cleanup on the phone.
struct ComputerHealthView: View {
    let model: ComputerToolsStore
    @State private var chosen: Set<String> = []

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if let panel = model.health {
                LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 8) {
                    metric("Memory", panel.health.ramUsedPercent.map { "\($0)%" } ?? "—")
                    metric("CPU", panel.health.cpu.map { "\(Int($0.rounded()))%" } ?? "—")
                    metric("Disk", panel.diskTotal.map { "\(computerByteCount(max(0, $0 - (panel.diskFree ?? 0)))) / \(computerByteCount($0))" } ?? "—")
                    metric("Level", panel.health.level ?? "normal")
                }
                section("Services") {
                    ForEach(panel.services) { service in
                        HStack(spacing: 8) {
                            Text(service.name).font(.caption).foregroundStyle(Palette.text)
                            Spacer(minLength: 0)
                            Text([service.state, service.pid.map { "pid \($0)" }, service.rss.map(computerByteCount)].compactMap { $0 }.joined(separator: " · "))
                                .font(.caption2).foregroundStyle(Palette.secondary)
                        }
                    }
                }
                section("Disk by service") {
                    ForEach(panel.disk.services) { entry in
                        HStack(spacing: 8) {
                            Text(entry.label).font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                            Spacer(minLength: 0)
                            Text(computerByteCount(entry.bytes)).font(.caption2).foregroundStyle(Palette.secondary)
                        }
                    }
                }
                section("Ports in use") {
                    if let note = panel.ports.note { Text(note).font(.caption2).foregroundStyle(Palette.tertiary) }
                    ForEach(panel.ports.ports) { port in
                        HStack(spacing: 8) {
                            Text("\(port.address):\(port.port.map(String.init) ?? "—")").font(.caption).foregroundStyle(Palette.text)
                            Spacer(minLength: 0)
                            Text([port.process, port.pid.map { "pid \($0)" }].compactMap { $0 }.joined(separator: " · "))
                                .font(.caption2).foregroundStyle(Palette.secondary)
                        }
                    }
                    if panel.ports.ports.isEmpty, panel.ports.note == nil {
                        Text("No listening ports reported.").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                }
                section("Largest workspace files") {
                    ForEach(panel.largeFiles) { file in
                        HStack(spacing: 8) {
                            Text(file.path).font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                            Spacer(minLength: 0)
                            Text(computerByteCount(file.size)).font(.caption2).foregroundStyle(Palette.secondary)
                        }
                    }
                    if panel.largeFiles.isEmpty {
                        Text("No workspace file is larger than 10 MB.").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                }
                section("Safe cleanup") {
                    HStack {
                        Text("\(computerByteCount(panel.cleanup.bytes)) listed").font(.caption).foregroundStyle(Palette.secondary)
                        Spacer(minLength: 0)
                        if !panel.cleanup.candidates.isEmpty {
                            Button(chosen.count == panel.cleanup.candidates.count ? "Clear" : "Select all") {
                                chosen = chosen.count == panel.cleanup.candidates.count ? [] : Set(panel.cleanup.candidates.map(\.id))
                            }
                            .buttonStyle(SecondaryButtonStyle())
                        }
                        Button("Clean selected") { Task { await model.clean(Array(chosen)) } }
                            .buttonStyle(PrimaryButtonStyle())
                            .disabled(chosen.isEmpty || model.busy)
                    }
                    ForEach(panel.cleanup.candidates) { candidate in
                        Button {
                            if chosen.contains(candidate.id) { chosen.remove(candidate.id) } else { chosen.insert(candidate.id) }
                        } label: {
                            HStack(spacing: 8) {
                                Image(systemName: chosen.contains(candidate.id) ? "checkmark.circle.fill" : "circle")
                                    .foregroundStyle(chosen.contains(candidate.id) ? Palette.accentFill : Palette.tertiary)
                                VStack(alignment: .leading, spacing: 1) {
                                    Text("\(candidate.label): \(candidate.name)").font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                                    Text(candidate.path).font(.caption2).foregroundStyle(Palette.tertiary).lineLimit(1)
                                }
                                Spacer(minLength: 0)
                                Text(computerByteCount(candidate.size)).font(.caption2).foregroundStyle(Palette.secondary)
                            }
                        }
                        .buttonStyle(.plain)
                    }
                    if panel.cleanup.candidates.isEmpty {
                        Text("Nothing to clean: no old snapshots, stale uploads or large files.").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                    Text("Old snapshots keep the ten newest. Nothing is deleted until you approve the exact list.").font(.caption2).foregroundStyle(Palette.tertiary)
                }
            } else {
                WaitingRow(model.loading ? "Reading this computer…" : "Health is not available for this bot.")
            }
            if model.loading { WaitingRow("Reading this computer…") }
        }
        .task { await model.loadHealth() }
        .onChange(of: model.health?.cleanup.candidates.map(\.id) ?? []) { _, ids in
            chosen = chosen.intersection(Set(ids))
        }
    }

    private func metric(_ title: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title).font(.caption).foregroundStyle(Palette.secondary)
            Text(value).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
    }

    private func section<Content: View>(_ title: String, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(L10n.tr(title)).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
            content()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }
}
