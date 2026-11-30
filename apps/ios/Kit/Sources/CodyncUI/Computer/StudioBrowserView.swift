import CodyncKit
import SwiftUI

struct StudioBrowserView: View {
    @Environment(BotStore.self) private var store
    @State private var browser = StudioBrowserStore()

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(browser.page?.title ?? "Studio browser") {
                if browser.canGoBack {
                    IconButton("Back", systemImage: "chevron.left") { Task { await browser.back(on: store) } }
                }
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await browser.refresh(on: store) } }
            }
            CardForm {
                CardSection(footer: "Read-only. Editing and restoring stay in OpenDesign on the computer.") {
                    if browser.loading { Spinner() }
                    if let error = browser.error { Text(error).foregroundStyle(Palette.danger).textSelection(.enabled) }
                    if let page = browser.page {
                        if page.items.isEmpty && (page.content ?? "").isEmpty {
                            Text(L10n.tr("No items here yet.")).foregroundStyle(Palette.secondary)
                        }
                        ForEach(page.items) { item in
                            Button {
                                Task { await browser.open(item.request, on: store) }
                            } label: {
                                HStack {
                                    VStack(alignment: .leading, spacing: 3) {
                                        Text(item.label).foregroundStyle(Palette.text)
                                        Text(item.detail).font(.caption).foregroundStyle(Palette.secondary)
                                    }
                                    Spacer()
                                    Image(systemName: "chevron.right").foregroundStyle(Palette.secondary)
                                }.frame(minHeight: 44).contentShape(Rectangle())
                            }.buttonStyle(.plain)
                        }
                        if let content = page.content {
                            Text(content).font(.system(.caption, design: .monospaced)).textSelection(.enabled)
                        }
                    }
                }
            }.animation(Motion.layout, value: browser.page?.title)
        }.background(Palette.background)
        .task { await browser.refresh(on: store) }
    }
}
