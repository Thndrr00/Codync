import CodyncKit
import SwiftUI

// Plugins (host/src/market/plugins): what waits in quarantine, what was approved, and the two ways
// to bring one in. Nothing a plugin carries is used until Approve.

/// A plugin's page: its manifest summary, capabilities, and the owner's verdict.
struct DesignPluginSheet: View {
    /// The entry as it is after an approval or a revocation, so the row behind refreshes too.
    let onChanged: (DesignPlugin) -> Void
    @Environment(BotStore.self) private var model
    @State private var shown: DesignPlugin
    @State private var busy = false
    @State private var error: String?

    init(plugin: DesignPlugin, onChanged: @escaping (DesignPlugin) -> Void) {
        self.onChanged = onChanged
        _shown = State(initialValue: plugin)
    }

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(shown.title.isEmpty ? shown.id : shown.title) {
                if busy {
                    Spinner()
                } else if shown.usable {
                    IconButton("Revoke", systemImage: "xmark.circle") { decide(false) }
                } else if shown.installed && !shown.revoked {
                    Button(L10n.tr("Approve")) { decide(true) }
                        .buttonStyle(.plain)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(Palette.text)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 7)
                        .background(Palette.bubbleAgent, in: Capsule())
                }
            }
            CardForm {
                CardSection("State") {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(L10n.tr(shown.stateLabel)).font(.body.weight(.semibold)).foregroundStyle(Palette.text)
                        Text(L10n.tr(explanation)).font(.subheadline).foregroundStyle(Palette.secondary)
                    }
                }
                CardSection("Manifest") {
                    ValueRow("Kind", value: shown.kind)
                    ValueRow("Version", value: shown.version)
                    if let spec = shown.specVersion { ValueRow("Spec", value: spec) }
                    if let name = shown.name { ValueRow("Id", value: name) }
                    if let mode = shown.mode { ValueRow("Mode", value: mode) }
                    if let system = shown.designSystem { ValueRow("Design system", value: system) }
                    if let path = shown.path {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(L10n.tr("Folder")).foregroundStyle(Palette.text)
                            Text(path).font(.caption.monospaced()).foregroundStyle(Palette.secondary).textSelection(.enabled)
                        }
                    }
                }
                if let description = shown.description, !description.isEmpty {
                    CardSection("About") {
                        Text(description).foregroundStyle(Palette.secondary).textSelection(.enabled)
                    }
                }
                CardSection("Capabilities",
                            footer: "Only prompt:inject is granted yet; a manifest asking for more is refused when it is read.") {
                    if (shown.capabilities ?? []).isEmpty {
                        Text(L10n.tr("None listed.")).foregroundStyle(Palette.secondary)
                    } else {
                        ForEach(shown.capabilities ?? [], id: \.self) { capability in
                            Text(capability).font(.body.monospaced()).foregroundStyle(Palette.text)
                        }
                    }
                }
                if let inputs = shown.inputs, !inputs.isEmpty {
                    CardSection("Inputs", footer: "Listed for a client that will render them; nothing answers them yet.") {
                        ForEach(inputs, id: \.id) { input in
                            ValueRow(input.label, detail: input.type, value: input.required == true ? L10n.tr("Required") : L10n.tr("Optional"))
                        }
                    }
                }
                CardSection("Integrity",
                            footer: "A digest of the files, not of who made them: it shows the payload didn't change after install.") {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(L10n.tr("SHA-256")).foregroundStyle(Palette.text)
                        Text(shown.sha256 ?? "—").font(.caption.monospaced()).foregroundStyle(Palette.secondary).textSelection(.enabled)
                    }
                    if let signer = shown.signedBy {
                        ValueRow("Signed by", detail: shown.signature, value: signer)
                    }
                }
                if let error {
                    CardSection {
                        Text(L10n.tr(error)).foregroundStyle(Palette.danger)
                    }
                }
            }
        }
        .background(Palette.background)
    }

    private var explanation: String {
        if shown.revoked {
            return "Approval was taken back. This version is never used or installed again; what an earlier approval installed stays."
        }
        if shown.approved {
            return "The owner approved these files. What it carries is installed and in use."
        }
        return shown.installed
            ? "Quarantined: the files are here, but nothing runs them and nothing was installed. Approve them to use it."
            : "Nothing is installed from this entry. Install it again to review the files."
    }

    private func decide(_ approve: Bool) {
        busy = true
        error = nil
        Task {
            do {
                let next = approve
                    ? try await model.approveDesignPlugin(shown)
                    : try await model.revokeDesignPlugin(shown)
                shown = next
                onChanged(next)
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}

/// Installing a plugin: a folder on this computer, an https archive, or an id the registry has.
struct InstallPluginSheet: View {
    /// The new entry, which waits unapproved.
    let onInstalled: (DesignPlugin) -> Void
    @Environment(BotStore.self) private var model
    @Environment(\.dismissModal) private var dismiss
    @State private var source = ""
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Install a plugin")
            CardForm {
                CardSection("Source",
                            footer: "A new payload always waits unapproved, even at a version that was approved before: an approval is about the files.") {
                    Field("Folder or URL") {
                        TextField("~/plugins/my-plugin", text: $source)
                            .plainTextInput()
                            .fieldBox()
                    }
                    Text(L10n.tr("A folder on this computer, an https .zip or .tar.gz, or an id this computer already knows."))
                        .font(.caption).foregroundStyle(Palette.secondary)
                }
                CardSection {
                    HStack(spacing: 10) {
                        Button(L10n.tr(busy ? "Installing…" : "Install"), action: install)
                            .buttonStyle(.primary)
                            .disabled(busy || source.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        Text(L10n.tr("Nothing is installed until you approve it.")).font(.caption).foregroundStyle(Palette.secondary)
                    }
                    if let error {
                        Text(L10n.tr(error)).foregroundStyle(Palette.danger)
                    }
                }
            }
        }
        .background(Palette.background)
    }

    private func install() {
        let trimmed = source.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        busy = true
        error = nil
        Task {
            do {
                let plugin = try await model.installDesignPlugin(source: trimmed)
                onInstalled(plugin)
                dismiss()
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}

/// Scaffolding a plugin: an id and a title write a minimal skill plugin to edit.
struct ScaffoldPluginSheet: View {
    @Environment(BotStore.self) private var model
    @Environment(\.dismissModal) private var dismiss
    @State private var id = ""
    @State private var title = ""
    @State private var busy = false
    @State private var error: String?
    @State private var written: PluginScaffold?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Create a plugin")
            CardForm {
                CardSection("New plugin",
                            footer: "A minimal skill plugin (open-design.json, skill/SKILL.md, README.md). A folder that isn't empty is never overwritten.") {
                    Field("Id") {
                        TextField("od-logo", text: $id).plainTextInput().fieldBox()
                    }
                    Field("Title") {
                        TextField("Logo system", text: $title).fieldBox()
                    }
                }
                CardSection {
                    Button(L10n.tr(busy ? "Writing…" : "Create"), action: scaffold)
                        .buttonStyle(.primary)
                        .disabled(busy || id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    if let written {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(written.path).font(.subheadline.monospaced()).foregroundStyle(Palette.text).textSelection(.enabled)
                            if let files = written.files, !files.isEmpty {
                                Text(files.joined(separator: ", ")).font(.caption).foregroundStyle(Palette.secondary)
                            }
                            if written.ok == false {
                                Text(L10n.tr("The manifest still has issues.")).font(.caption).foregroundStyle(Palette.danger)
                            }
                        }
                    }
                    if let error {
                        Text(L10n.tr(error)).foregroundStyle(Palette.danger)
                    }
                }
            }
        }
        .background(Palette.background)
    }

    private func scaffold() {
        let trimmed = id.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        busy = true
        error = nil
        let name = title.trimmingCharacters(in: .whitespacesAndNewlines)
        Task {
            do {
                written = try await model.scaffoldDesignPlugin(id: trimmed, title: name.isEmpty ? trimmed : name)
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
