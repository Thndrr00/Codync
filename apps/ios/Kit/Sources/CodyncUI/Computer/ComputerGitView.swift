import CodyncKit
import SwiftUI

/// The bot workspace's git panel on the phone: status, diff, commit, branches, push and a pull request.
struct ComputerGitView: View {
    let model: ComputerToolsStore
    @State private var tab = "changes"
    @State private var message = ""
    @State private var branch = ""
    @State private var pr = false
    @State private var prTitle = ""
    @State private var prBody = ""
    @State private var base = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if let panel = model.git {
                if !panel.available || !panel.repository {
                    Text(panel.message ?? "This folder is not a git repository.").font(.body).foregroundStyle(Palette.secondary)
                    Button("Check again") { Task { await model.loadGit() } }.buttonStyle(SecondaryButtonStyle())
                } else {
                    HStack(spacing: 8) {
                        Text(panel.branch ?? "HEAD").font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                        if let remote = panel.repositoryName ?? panel.remote {
                            Text(remote).font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                        }
                        Spacer(minLength: 0)
                        Button("Push") { Task { await model.push() } }.buttonStyle(SecondaryButtonStyle()).disabled(model.busy)
                        Button("Pull request") { pr.toggle() }.buttonStyle(SecondaryButtonStyle()).disabled(panel.remote == nil)
                    }
                    SegmentedChoice(selection: $tab, options: [("changes", "Changes"), ("branches", "Branches"), ("history", "History")])
                    if tab == "changes" {
                        ForEach(panel.status) { row in
                            Button {
                                Task { await model.showDiff(row.path) }
                            } label: {
                                HStack(spacing: 8) {
                                    Text(row.status).font(.caption2).foregroundStyle(Palette.tertiary).frame(width: 56, alignment: .leading)
                                    Text(row.originalPath.map { "\($0) → \(row.path)" } ?? row.path)
                                        .font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                                    Spacer(minLength: 0)
                                }
                            }
                            .buttonStyle(.plain)
                            Hairline()
                        }
                        if panel.clean { Text("Everything is committed.").font(.caption).foregroundStyle(Palette.tertiary) }
                        if let diff = model.gitDiff {
                            ScrollView {
                                Text(diff.diff.isEmpty ? "No changes here." : diff.diff)
                                    .font(.system(.caption2, design: .monospaced)).foregroundStyle(Palette.text)
                                    .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
                            }
                            .frame(maxHeight: 220)
                        }
                        TextField("Commit message", text: $message, axis: .vertical).fieldBox()
                        HStack {
                            Button("Commit every change") {
                                let value = message
                                message = ""
                                Task { await model.commit(message: value, all: true, paths: []) }
                            }
                            .buttonStyle(PrimaryButtonStyle())
                            .disabled(message.trimmingCharacters(in: .whitespaces).isEmpty || model.busy)
                            Spacer(minLength: 0)
                        }
                    }
                    if tab == "branches" {
                        HStack(spacing: 8) {
                            TextField("New branch", text: $branch).fieldBox()
                            Button("Create") {
                                let value = branch
                                branch = ""
                                Task { await model.createBranch(value) }
                            }
                            .buttonStyle(PrimaryButtonStyle())
                            .disabled(branch.trimmingCharacters(in: .whitespaces).isEmpty || model.busy)
                        }
                        ForEach(panel.branches) { item in
                            HStack {
                                Text(item.name).font(.subheadline).foregroundStyle(Palette.text)
                                if item.current { Text("current").font(.caption2).foregroundStyle(Palette.tertiary) }
                                Spacer(minLength: 0)
                                if !item.current {
                                    Button("Switch") { Task { await model.checkout(item.name) } }.buttonStyle(SecondaryButtonStyle())
                                }
                            }
                            Hairline()
                        }
                    }
                    if tab == "history" {
                        ForEach(model.gitLog) { commit in
                            HStack(spacing: 8) {
                                Text(commit.short).font(.system(.caption, design: .monospaced)).foregroundStyle(Palette.secondary)
                                Text(commit.subject).font(.caption).foregroundStyle(Palette.text).lineLimit(1)
                                Spacer(minLength: 0)
                                Text(computerWhen(commit.at, milliseconds: false)).font(.caption2).foregroundStyle(Palette.tertiary)
                            }
                            Hairline()
                        }
                        if model.gitLog.isEmpty { Text("No commits yet.").font(.caption).foregroundStyle(Palette.tertiary) }
                    }
                    if pr {
                        VStack(alignment: .leading, spacing: 8) {
                            TextField("Pull request title", text: $prTitle).fieldBox()
                            TextField("Description", text: $prBody, axis: .vertical).fieldBox()
                            ScrollView(.horizontal) {
                                HStack(spacing: 6) {
                                    ForEach(prBases(panel), id: \.self) { name in
                                        Button(name) { base = name }
                                            .buttonStyle(SecondaryButtonStyle())
                                            .opacity(base.isEmpty || base == name ? 1 : 0.5)
                                    }
                                }
                            }
                            Text(panel.githubConfigured ? "The pull request uses the GitHub connection on this computer." : "Connect GitHub in Settings on this computer first.")
                                .font(.caption2).foregroundStyle(panel.githubConfigured ? Palette.secondary : Palette.danger)
                            Button("Open pull request") {
                                let chosenBase = base.isEmpty ? (panel.defaultBranch ?? panel.branches.first(where: { !$0.current })?.name ?? "main") : base
                                Task { await model.pullRequest(title: prTitle, text: prBody, base: chosenBase) }
                                pr = false
                            }
                            .buttonStyle(PrimaryButtonStyle())
                            .disabled(prTitle.trimmingCharacters(in: .whitespaces).isEmpty || model.busy)
                        }
                        .padding(10)
                        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }
                }
            } else {
                WaitingRow(model.loading ? "Reading git…" : "Git is not available for this bot.")
            }
            if model.loading { WaitingRow("Reading git…") }
        }
        .task { await model.loadGit() }
    }

    /// Branches a pull request can target: the default first, then the rest of what origin has.
    private func prBases(_ panel: GitPanel) -> [String] {
        var names = Set(panel.remoteBranches ?? [])
        for item in panel.branches where !item.current { names.insert(item.name) }
        if let current = panel.branch { names.remove(current) }
        var ordered = Array(names)
        if let fallback = panel.defaultBranch, !names.contains(fallback) { ordered.insert(fallback, at: 0) }
        return Array(ordered.prefix(8))
    }
}
