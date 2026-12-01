import CodyncKit
import SwiftUI

public struct RosterFilterControls: View {
    @Binding var query: String
    @Binding var filter: RosterFilter
    @Binding var byProject: Bool
    @Binding var showHistory: Bool
    @Binding var showEverything: Bool
    /// The computers shown, for the roster's attention badge.
    let attentionStores: [BotStore]
    /// Opens the unified attention inbox; nil hides its badge.
    let openAttention: (() -> Void)?
    /// The saved view narrowing the roster now, and what to do when the person picks one.
    let activeView: RosterView?
    let applyView: ((RosterView) -> Void)?
    /// The person picked a status filter themselves, so a saved view no longer narrows the roster.
    let onFilterChange: (() -> Void)?

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(query: Binding<String>, filter: Binding<RosterFilter>, byProject: Binding<Bool>, showHistory: Binding<Bool>,
                showEverything: Binding<Bool>,
                attentionStores: [BotStore] = [], openAttention: (() -> Void)? = nil,
                activeView: RosterView? = nil, applyView: ((RosterView) -> Void)? = nil,
                onFilterChange: (() -> Void)? = nil) {
        _query = query
        _filter = filter
        _byProject = byProject
        _showHistory = showHistory
        _showEverything = showEverything
        self.attentionStores = attentionStores
        self.openAttention = openAttention
        self.activeView = activeView
        self.applyView = applyView
        self.onFilterChange = onFilterChange
    }

    public var body: some View {
        VStack(spacing: 8) {
            SearchField(text: $query)
            HStack {
                DropdownMenu {
                    RosterFilter.allCases.map { value in
                        MenuItem(value.title, selected: filter == value) {
                            withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { filter = value }
                            onFilterChange?()
                        }
                    }
                } label: { Text(filter.title).font(.caption) }
                Spacer()
                if let applyView {
                    RosterViewsButton(stores: attentionStores, active: activeView, currentFilter: filter, apply: applyView)
                        .id(attentionStores.map(\.computer.id).joined(separator: ","))
                }
                if let openAttention, !attentionStores.isEmpty {
                    AttentionBadgeButton(stores: attentionStores, open: openAttention)
                        .id(attentionStores.map(\.computer.id).joined(separator: ","))
                }
                Button(byProject ? "By project" : "Manual order") { withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { byProject.toggle() } }
                    .buttonStyle(.secondary)
                Button { withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { showHistory = true } } label: { Image(systemName: "magnifyingglass").accessibilityLabel("Search history") }
                    .buttonStyle(.secondary)
                Button { withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { showEverything = true } } label: {
                    Image(systemName: "sparkle.magnifyingglass").accessibilityLabel("Search everything")
                }
                .buttonStyle(.secondary)
            }
        }.padding(.vertical, 8)
    }
}
