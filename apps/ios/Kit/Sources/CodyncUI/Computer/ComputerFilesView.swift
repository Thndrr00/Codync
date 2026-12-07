import CodyncKit
import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// The workspace file manager on the phone: browse, preview, upload, download, rename/delete with approval and history.
struct ComputerFilesView: View {
    let model: ComputerToolsStore
    @State private var importing = false
    @State private var renaming: WorkspaceEntry?
    @State private var renameText = ""
    @State private var showHistory = false

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 8) {
                Button("Up") {
                    let parts = model.path.split(separator: "/").map(String.init)
                    Task { await model.load(path: parts.dropLast().joined(separator: "/")) }
                }
                .buttonStyle(SecondaryButtonStyle())
                .disabled(model.path.isEmpty)
                Button("Upload") { importing = true }
                    .buttonStyle(PrimaryButtonStyle())
                    .disabled(model.busy)
                Button("Refresh") { Task { await model.load() } }
                    .buttonStyle(SecondaryButtonStyle())
                    .disabled(model.loading)
                Spacer(minLength: 0)
                Text(model.path.isEmpty ? "/" : "/\(model.path)")
                    .font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
            }
            if let upload = model.uploadName, let progress = model.uploadProgress {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Uploading \(upload) · \(Int(progress * 100))%").font(.caption).foregroundStyle(Palette.text)
                    Capsule().fill(Palette.accentFill).frame(width: 160 * progress, height: 4)
                        .frame(maxWidth: 160, alignment: .leading)
                        .background(Capsule().fill(Palette.tertiary.opacity(0.25)).frame(maxWidth: 160), alignment: .leading)
                }
            }
            if let failure = model.uploadFailure {
                VStack(alignment: .leading, spacing: 4) {
                    Text(failure).font(.caption).foregroundStyle(Palette.danger)
                    HStack(spacing: 8) {
                        Button("Retry") { Task { await model.retryUpload() } }
                            .buttonStyle(SecondaryButtonStyle())
                            .disabled(model.busy)
                        Button("Dismiss") { model.dismissUpload() }
                            .buttonStyle(SecondaryButtonStyle())
                    }
                }
            }
            ForEach(model.files) { entry in
                HStack(spacing: 10) {
                    Image(systemName: entry.directory ? "folder" : entry.link ? "link" : "doc")
                        .font(.system(size: 18)).foregroundStyle(Palette.secondary)
                    Button {
                        Task { await model.open(entry) }
                    } label: {
                        VStack(alignment: .leading, spacing: 1) {
                            Text(entry.name).font(.subheadline).foregroundStyle(Palette.text).lineLimit(1)
                            if !entry.directory, !entry.link {
                                Text(computerByteCount(entry.size)).font(.caption2).foregroundStyle(Palette.tertiary)
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .buttonStyle(.plain)
                    .disabled(entry.link)
                    if !entry.directory {
                        IconButton("Download \(entry.name)", systemImage: "arrow.down.to.line") {
                            Task { await model.download(joined(entry)) }
                        }
                    }
                }
                .padding(.vertical, 4)
                .contextActions {
                    guard !entry.directory else { return [] }
                    return [
                        MenuItem("Download", icon: "arrow.down.to.line") { Task { await model.download(joined(entry)) } },
                        MenuItem("Rename", icon: "pencil") { renaming = entry; renameText = entry.name },
                        MenuItem("Delete", icon: "trash", destructive: true) { Task { await model.delete(joined(entry)) } },
                    ]
                }
                Hairline()
            }
            if model.files.isEmpty, !model.loading {
                Text("This folder is empty.").font(.caption).foregroundStyle(Palette.tertiary)
            }
            if model.loading {
                WaitingRow("Loading…")
            }
            if let info = model.info {
                VStack(alignment: .leading, spacing: 8) {
                    HStack(spacing: 8) {
                        Text(info.name).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text).lineLimit(1)
                        Spacer(minLength: 0)
                        Text(computerByteCount(info.size)).font(.caption).foregroundStyle(Palette.secondary)
                        Button("Download") { Task { await model.download(joinedPath(info.name)) } }
                            .buttonStyle(SecondaryButtonStyle())
                        Button(showHistory ? "Hide history" : "History") { showHistory.toggle(); if showHistory { Task { await model.loadHistory(joinedPath(info.name)) } } }
                            .buttonStyle(SecondaryButtonStyle())
                    }
                    if let data = model.previewImage, let image = UIImage(data: data) {
                        Image(uiImage: image).resizable().scaledToFit().frame(maxHeight: 320)
                            .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                    } else if let text = model.preview?.text {
                        ScrollView {
                            Text(text).font(.system(.caption, design: .monospaced)).foregroundStyle(Palette.text)
                                .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
                        }
                        .frame(maxHeight: 300)
                    } else if model.preview?.binary == true {
                        Text("This file is binary; download it to open it.").font(.caption).foregroundStyle(Palette.secondary)
                    }
                    if model.preview?.truncated == true {
                        Text("Preview cut at 128 KiB.").font(.caption2).foregroundStyle(Palette.tertiary)
                    }
                    if showHistory {
                        HStack(spacing: 6) {
                            Text("Change history").font(.caption.weight(.semibold)).foregroundStyle(Palette.text)
                            Spacer(minLength: 0)
                            Text("\(model.history.count) of \(model.historyTotal)")
                                .font(.caption2).foregroundStyle(Palette.tertiary)
                            if model.historyNext != nil {
                                Button("Older changes") { Task { await model.loadOlderHistory() } }
                                    .buttonStyle(SecondaryButtonStyle())
                            }
                        }
                        ForEach(model.history) { event in
                            HStack(spacing: 6) {
                                Text(event.action).font(.caption.weight(.semibold)).foregroundStyle(Palette.text)
                                Text(event.from.map { "\($0) → \(event.path)" } ?? event.path)
                                    .font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                                Spacer(minLength: 0)
                                Text("\(computerByteCount(event.size)) · \(computerWhen(event.at))")
                                    .font(.caption2).foregroundStyle(Palette.tertiary)
                            }
                        }
                        if model.history.isEmpty {
                            Text("No changes recorded for this file yet.").font(.caption2).foregroundStyle(Palette.tertiary)
                        }
                    }
                }
                .padding(12)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
            }
        }
        .task { await model.load(path: "") }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.data], allowsMultipleSelection: false) { result in
            switch result {
            case .failure(let error):
                let message = error.localizedDescription
                Task { @MainActor in model.report("Could not open that file: \(message)") }
            case .success(let urls):
                guard let url = urls.first else { return }
                let access = url.startAccessingSecurityScopedResource()
                defer { if access { url.stopAccessingSecurityScopedResource() } }
                if let size = try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize,
                   WorkspaceLimits.isTooLarge(Int64(size)) {
                    Task { @MainActor in model.report("A workspace file is at most 100 MiB.") }
                    return
                }
                do {
                    let data = try Data(contentsOf: url)
                    Task { await model.upload(name: url.lastPathComponent, data: data) }
                } catch {
                    let message = error.localizedDescription
                    let name = url.lastPathComponent
                    Task { @MainActor in model.report("Could not read \(name): \(message)") }
                }
            }
        }
        .codyncDialog("Rename file", isPresented: Binding(get: { renaming != nil }, set: { if !$0 { renaming = nil } }),
                      field: DialogField("New name", text: $renameText),
                      actions: { [
                        DialogAction("Rename") {
                            if let entry = renaming { Task { await model.rename(joined(entry), to: renameText) } }
                            renaming = nil
                        }
                      ] })
    }

    private func joined(_ entry: WorkspaceEntry) -> String {
        joinedPath(entry.name)
    }

    private func joinedPath(_ name: String) -> String {
        model.path.isEmpty ? name : "\(model.path)/\(name)"
    }
}
