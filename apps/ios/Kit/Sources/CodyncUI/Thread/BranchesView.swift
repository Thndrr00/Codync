import CodyncKit
import Observation
import SwiftUI

/// A bot's conversation branches: named side conversations with their own session.
@MainActor @Observable final class BranchesModel {
    let botId: String
    private(set) var branches: [Branch] = []
    private(set) var busy = false
    private(set) var error: String?

    init(botId: String) { self.botId = botId }

    func load(_ store: BotStore) async {
        do {
            branches = try await store.withLink { try await $0.branches(botId: self.botId) }
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    func create(_ store: BotStore, name: String, color: String) async -> Branch? {
        guard !busy else { return nil }
        busy = true
        defer { busy = false }
        do {
            let branch = try await store.withLink { try await $0.createBranch(botId: self.botId, fromEntryId: nil, name: name, color: color) }
            branches.insert(branch, at: 0)
            return branch
        } catch {
            self.error = error.localizedDescription
            return nil
        }
    }

    func change(_ store: BotStore, branch: Branch, action: String) async -> Branch? {
        guard !busy else { return nil }
        busy = true
        defer { busy = false }
        do {
            let next = try await store.withLink { try await $0.updateBranch(botId: self.botId, branchId: branch.id, action: action) }
            replace(next)
            return next
        } catch {
            self.error = error.localizedDescription
            return nil
        }
    }

    func replace(_ branch: Branch) {
        if let index = branches.firstIndex(where: { $0.id == branch.id }) { branches[index] = branch }
        else { branches.insert(branch, at: 0) }
    }
}

/// The branch list and its create form.
public struct BranchesView: View {
    let botId: String
    @State private var model: BranchesModel
    @State private var open: Branch?
    @State private var name = ""
    @State private var color = "blue"
    /// A branch the caller named (`branch:<id>`), opened once its list arrives.
    @State private var openingReplyThread: String?
    @Environment(BotStore.self) private var store

    public init(botId: String) {
        self.botId = botId
        _model = State(initialValue: BranchesModel(botId: botId))
    }

    /// Opens this view already on one branch, named by its `threadId` (`branch:<id>`): the reply-in-thread sheet sends
    /// the branch it just opened, so its conversation shows without a second tap.
    init(botId: String, openingReplyThread thread: String?) {
        self.botId = botId
        _model = State(initialValue: BranchesModel(botId: botId))
        _openingReplyThread = State(initialValue: thread)
    }

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Branches")
            CardForm {
                if let error = model.error {
                    Text(error).font(.caption).foregroundStyle(Palette.danger)
                }
                if model.branches.isEmpty {
                    Text("No branches yet. Start one to work in parallel without changing the main chat.")
                        .font(.subheadline).foregroundStyle(Palette.secondary)
                } else {
                    CardSection {
                        ForEach(model.branches) { branch in
                            HStack(spacing: 10) {
                                Circle().fill(avatarColor(branch.color)).frame(width: 9, height: 9)
                                Button {
                                    open = branch
                                } label: {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(branch.name).font(.body.weight(.semibold)).foregroundStyle(Palette.text)
                                        Text([branch.stateTitle, branch.summary.isEmpty ? branch.parentText : branch.summary]
                                            .filter { !$0.isEmpty }.joined(separator: " · "))
                                            .font(.caption).foregroundStyle(Palette.secondary).lineLimit(2)
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                }
                                .buttonStyle(.plain)
                                if branch.isOpen {
                                    Button("Bring back") { Task { if let next = await model.change(store, branch: branch, action: "merge") { open = next } } }
                                        .buttonStyle(.secondary)
                                        .disabled(model.busy)
                                } else {
                                    Button("Reopen") { Task { _ = await model.change(store, branch: branch, action: "reopen") } }
                                        .buttonStyle(.secondary)
                                        .disabled(model.busy)
                                }
                            }
                            .padding(.vertical, 4)
                        }
                    }
                }
                VStack(alignment: .leading, spacing: 10) {
                    Text("New branch").font(.system(size: 15, weight: .semibold))
                    SearchField("For example: try the parser rewrite", text: $name)
                    HStack(spacing: 8) {
                        ForEach(branchColors, id: \.self) { id in
                            Button {
                                color = id
                            } label: {
                                Circle().fill(avatarColor(id)).frame(width: 22, height: 22)
                                    .overlay(Circle().strokeBorder(Palette.text, lineWidth: color == id ? 2 : 0))
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel(id)
                        }
                    }
                    Button("Start branch") {
                        Task {
                            if let branch = await model.create(store, name: name, color: color) {
                                name = ""
                                open = branch
                            }
                        }
                    }
                    .buttonStyle(.primary)
                    .disabled(model.busy || name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        .background(Palette.background)
        .task { await model.load(store) }
        // The reply-in-thread sheet names the branch it just opened: show its conversation once the list has it.
        .onChange(of: model.branches.map(\.id), initial: true) { _, ids in
            guard let thread = openingReplyThread,
                  let branch = model.branches.first(where: { "branch:\($0.id)" == thread }), ids.contains(branch.id) else { return }
            open = branch
            openingReplyThread = nil
        }
        .codyncSheet(item: $open) { branch in
            BranchConversationView(botId: botId, branch: branch) { next in
                model.replace(next)
                open = next
            }
        }
    }
}

/// One branch's own conversation, with its composer and the action that brings it back.
struct BranchConversationView: View {
    let botId: String
    @State var branch: Branch
    let onBranch: (Branch) -> Void
    @Environment(BotStore.self) private var store
    @Environment(\.dismissModal) private var dismiss
    @State private var entries: [Entry] = []
    @State private var loading = true
    @State private var error: String?
    @State private var busy = false
    @State private var replyingTo: Entry?
    @State private var showTrace = false

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(branch.name)
            HStack(spacing: 8) {
                Circle().fill(avatarColor(branch.color)).frame(width: 9, height: 9)
                Text(branch.stateTitle).font(.caption).foregroundStyle(Palette.secondary)
                Spacer()
                if branch.isOpen {
                    Button("Bring changes back") { Task { await change("merge") } }.buttonStyle(.secondary)
                    Button("Archive") { Task { await change("archive") } }.buttonStyle(.secondary)
                } else {
                    Button("Reopen") { Task { await change("reopen") } }.buttonStyle(.secondary)
                }
            }
            .padding(.horizontal, 20)
            .padding(.bottom, 8)
            if let error { Text(error).font(.caption).foregroundStyle(Palette.danger).padding(.horizontal, 20) }
            ScrollView {
                LazyVStack(spacing: 0) {
                    if loading { Spinner(size: 16).padding(24) }
                    if !loading, entries.isEmpty {
                        Text("This branch starts from the main chat. Send it a note to begin.")
                            .font(.subheadline).foregroundStyle(Palette.secondary).padding(24)
                    }
                    ForEach(entries.filter(\.isChat)) { entry in
                        ChatRow(entry: entry, groupStart: true, chat: store.bots[botId], openTrace: { showTrace = true })
                    }
                    if let bot = store.bots[botId], bot.isWorking(in: botId, thread: branch.threadId) {
                        WorkingIndicator(bot: bot, steps: Entry.workingSteps(entries))
                            .padding(.horizontal, 20)
                            .padding(.top, 8)
                    }
                }
                .padding(.vertical, 8)
            }
            Group {
                if branch.isOpen {
                    Composer(botId: botId, replyingTo: $replyingTo, thread: branch.threadId)
                        .padding(.bottom, 6)
                } else {
                    Text("This branch is \(branch.stateTitle.lowercased()). Reopen it to keep working.")
                        .font(.caption).foregroundStyle(Palette.secondary).padding(16)
                }
            }
            .codyncSheet(isPresented: $showTrace) { TraceView(botId: botId) }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func load() async {
        loading = true
        defer { loading = false }
        do {
            entries = try await store.withLink { try await $0.branchEntries(botId: botId, threadId: branch.threadId) }
            error = nil
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func change(_ action: String) async {
        guard !busy else { return }
        busy = true
        defer { busy = false }
        do {
            branch = try await store.withLink { try await $0.updateBranch(botId: botId, branchId: branch.id, action: action) }
            onBranch(branch)
            if action != "merge" { await load() }
        } catch {
            self.error = error.localizedDescription
        }
    }
}

private func avatarColor(_ id: String) -> Color { AvatarPalette.color(id) }
