import CodyncKit
import SwiftUI
import UIKit

/// The bot's terminals on the phone: read the live output, search it, copy it and approve closing a tab.
/// Typing is desktop/TUI only; the host refuses it from a paired phone.
struct ComputerTerminalView: View {
    let model: ComputerToolsStore
    @State private var query = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Read-only on this phone. Open a terminal on the desktop or terminal UI to type; here you can read, search, copy and approve closing one.")
                .font(.caption).foregroundStyle(Palette.secondary)
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    ForEach(model.tabs) { tab in
                        HStack(spacing: 4) {
                            Button {
                                Task { await model.attach(tab.id) }
                            } label: {
                                VStack(alignment: .leading, spacing: 1) {
                                    Text(tab.title).font(.caption.weight(model.selectedTab == tab.id ? .semibold : .regular)).foregroundStyle(Palette.text)
                                    Text(tab.alive ? "running" : "ended").font(.caption2).foregroundStyle(Palette.tertiary)
                                }
                            }
                            .buttonStyle(.plain)
                            IconButton("Close \(tab.title)", systemImage: "xmark") { Task { await model.closeTerminal(tab.id) } }
                        }
                        .padding(.horizontal, 8).padding(.vertical, 4)
                        .background(model.selectedTab == tab.id ? Palette.surface : .clear, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                    }
                    if model.tabs.isEmpty { Text("No terminals yet.").font(.caption).foregroundStyle(Palette.tertiary) }
                }
            }
            if model.selectedTab != nil {
                HStack(spacing: 6) {
                    Button("Copy output") { UIPasteboard.general.string = model.terminalOutput }
                        .buttonStyle(SecondaryButtonStyle())
                    IconButton("Reconnect", systemImage: "arrow.clockwise") {
                        if let id = model.selectedTab { Task { await model.attach(id) } }
                    }
                    Text(model.terminalAlive ? "running" : model.terminalExit.map { "exited \($0)" } ?? "ended")
                        .font(.caption2).foregroundStyle(Palette.tertiary)
                    Spacer(minLength: 0)
                }
                ScrollView {
                    Text(model.terminalOutput.isEmpty ? "The terminal is empty." : model.terminalOutput)
                        .font(.system(.caption2, design: .monospaced)).foregroundStyle(Palette.text)
                        .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
                        .padding(10)
                }
                .frame(minHeight: 220, maxHeight: 360)
                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                SearchField("Find in this terminal", text: $query)
                    .onSubmit { Task { await model.searchTerminal(query) } }
                ForEach(model.terminalMatches) { match in
                    Text("L\(match.line): \(match.text)").font(.caption2).foregroundStyle(Palette.secondary).lineLimit(1)
                }
            }
        }
        .task {
            await model.loadTabs()
            while !Task.isCancelled {
                try? await Task.sleep(for: .milliseconds(1200))
                await model.pollTerminal()
            }
        }
    }
}
