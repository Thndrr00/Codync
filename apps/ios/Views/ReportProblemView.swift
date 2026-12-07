import CodyncKit
import CodyncUI
import PhotosUI
import SwiftUI

/// Settings → Report a problem. The host builds the exact report first; nothing is sent until the person confirms.
/// Messages, files and bot names are never part of it: errors are types and frames, and a screenshot is added only
/// when the person picks one.
struct ReportProblemView: View {
    @Environment(AppStore.self) private var app
    @Environment(\.dynamicTypeSize) private var typeSize
    @State private var description = ""
    @State private var includeErrors = true
    @State private var includeLog = false
    @State private var pickerItem: PhotosPickerItem?
    @State private var screenshot: Data?
    @State private var preview: ProblemReportPreview?
    @State private var reports: [ProblemReport] = []
    @State private var busy: Busy = .idle
    @State private var error: String?
    @State private var sent: String?

    private enum Busy: Equatable { case idle, preview, submit }

    private var store: BotStore? { app.currentStore }
    private var canPreview: Bool { store != nil && description.trimmingCharacters(in: .whitespacesAndNewlines).count >= 3 }
    /// The open bot and its last failed turn: identifiers only, never the message.
    private var failedEntry: Entry? {
        guard let store, let bot = store.selection else { return nil }
        return store.chat(bot).last { $0.data.style == "error" }
    }

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(L10n.tr("Report a problem"))
            ScrollView {
                CardForm {
                    CardSection(footer: L10n.tr("Nothing is sent until you confirm. Messages and files stay on this computer; a screenshot is attached only when you choose one.")) {
                        TextField(L10n.tr("What went wrong? What did you expect?"), text: $description, axis: .vertical)
                            .lineLimit(3...6)
                            .textFieldStyle(.plain)
                            .onChange(of: description) { _, _ in preview = nil; sent = nil }
                        Toggle(L10n.tr("Include recent errors"), isOn: $includeErrors)
                            .toggleStyle(.codync)
                            .accessibilityHint(L10n.tr("Adds the latest errors, never your messages."))
                            .onChange(of: includeErrors) { _, _ in preview = nil }
                        Toggle(L10n.tr("Include the end of the host log"), isOn: $includeLog)
                            .toggleStyle(.codync)
                            .accessibilityHint(L10n.tr("Adds the end of the host log, with secrets removed."))
                            .onChange(of: includeLog) { _, _ in preview = nil }
                    }
                    CardSection(title: L10n.tr("Screenshot")) {
                        PhotosPicker(selection: $pickerItem, matching: .images) {
                            Label(L10n.tr(screenshot == nil ? "Attach a screenshot" : "Replace the screenshot"), systemImage: "photo")
                                .foregroundStyle(Palette.text)
                        }
                        .accessibilityHint(L10n.tr(screenshot == nil
                            ? "Adds one image to the report."
                            : "Replaces the attached image."))
                        .onChange(of: pickerItem) { _, item in
                            guard let item else { return }
                            Task {
                                do {
                                    guard let data = try await item.loadTransferable(type: Data.self),
                                          let small = compressed(data) else {
                                        throw ReportProblemError.unreadable
                                    }
                                    screenshot = small
                                    preview = nil
                                    error = nil
                                } catch {
                                    self.error = L10n.tr("The screenshot could not be read.")
                                }
                            }
                        }
                        if let screenshot {
                            Text("\(screenshot.count / 1024) KB")
                                .font(.caption)
                                .foregroundStyle(Palette.tertiary)
                        }
                    }
                    CardSection {
                        // At the largest text size the two actions stack, each full width, instead of
                        // squeezing "Send report" to an ellipsis.
                        if typeSize.isAccessibilitySize {
                            VStack(alignment: .leading, spacing: 8) {
                                previewButton.frame(maxWidth: .infinity)
                                sendButton.frame(maxWidth: .infinity)
                            }
                        } else {
                            HStack(spacing: 8) {
                                previewButton
                                sendButton
                            }
                        }
                        if let preview {
                            VStack(alignment: .leading, spacing: 4) {
                                Text(L10n.tr("This is what will be sent")).font(.footnote).fontWeight(.semibold)
                                Text("Codync \(preview.versions.host) · app \(preview.versions.app) · \(preview.platform)")
                                    .font(.caption).foregroundStyle(Palette.secondary)
                                Text("\(preview.errors?.count ?? 0) recent errors\(includeLog ? " · \(preview.logLines) log lines" : "")\(screenshot != nil ? " · one screenshot" : "")")
                                    .font(.caption).foregroundStyle(Palette.secondary)
                                Text(L10n.tr("The report names the bot, turn and session only. It never includes messages, files, file names or paths."))
                                    .font(.caption).foregroundStyle(Palette.tertiary)
                            }
                            .padding(.top, 4)
                        }
                        if let sent {
                            Text(sent).font(.footnote).foregroundStyle(Palette.secondary)
                        }
                        if let error {
                            Text(L10n.tr(error)).font(.footnote).foregroundStyle(Palette.danger)
                        }
                    }
                    if !reports.isEmpty {
                        CardSection(title: L10n.tr("Recent reports")) {
                            ForEach(reports.prefix(5)) { report in
                                HStack(alignment: .firstTextBaseline, spacing: 8) {
                                    Text(Date(timeIntervalSince1970: Double(report.at) / 1000), format: .dateTime.month().day().hour().minute())
                                        .font(.caption).foregroundStyle(Palette.secondary)
                                        .layoutPriority(1)
                                    Text(report.description.isEmpty ? L10n.tr(report.kind) : report.description)
                                        .font(.caption).foregroundStyle(Palette.secondary)
                                        .lineLimit(2)
                                    Spacer(minLength: 4)
                                    Text(report.state == "sent"
                                         ? (report.screenshot == nil ? L10n.tr("sent") : L10n.tr("sent, with screenshot"))
                                         : (report.nextAttemptAt == nil ? L10n.tr("not sent") : L10n.tr("retrying")))
                                        .font(.caption).foregroundStyle(Palette.tertiary)
                                    if report.state == "failed" {
                                        Button(L10n.tr("Retry")) { Task { await retry(report) } }
                                            .buttonStyle(.secondary)
                                            .accessibilityHint(L10n.tr("Tries to send this report again."))
                                            .disabled(busy != .idle)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await loadReports() }
    }

    private var previewButton: some View {
        Button(L10n.tr(busy == .preview ? "Preparing…" : "Preview")) { Task { await makePreview() } }
            .buttonStyle(.secondary)
            .accessibilityHint(L10n.tr("Shows exactly what will be sent before you confirm."))
            .disabled(!canPreview || busy != .idle)
    }

    private var sendButton: some View {
        Button(L10n.tr(busy == .submit ? "Sending…" : "Send report")) { Task { await submit() } }
            .buttonStyle(.primary)
            .accessibilityHint(L10n.tr("Sends the report you previewed."))
            .disabled(preview == nil || busy != .idle)
    }

    private func makePreview() async {
        guard let store else { return }
        busy = .preview
        error = nil
        sent = nil
        do {
            preview = try await store.problemReportPreview(
                description: description,
                includeErrors: includeErrors,
                includeLog: includeLog,
                screenshot: screenshot?.base64EncodedString(),
                botId: store.selection,
                entryId: failedEntry?.id)
        } catch {
            self.error = error.localizedDescription
        }
        busy = .idle
    }

    private func submit() async {
        guard let store, preview != nil else { return }
        busy = .submit
        error = nil
        do {
            let report = try await store.submitProblemReport(
                description: description,
                includeErrors: includeErrors,
                includeLog: includeLog,
                screenshot: screenshot?.base64EncodedString(),
                botId: store.selection,
                entryId: failedEntry?.id)
            // "Sent" is the host's word: a failed delivery stays on the computer and is retried.
            sent = report.state == "sent"
                ? L10n.tr("Report sent. Thank you.")
                : L10n.tr("The report was saved. Codync will retry it.")
            description = ""
            screenshot = nil
            pickerItem = nil
            preview = nil
            await loadReports()
        } catch {
            self.error = error.localizedDescription
        }
        busy = .idle
    }

    private func retry(_ failed: ProblemReport) async {
        guard let store else { return }
        busy = .submit
        error = nil
        do {
            let report = try await store.retryProblemReport(id: failed.id)
            sent = report.state == "sent"
                ? L10n.tr("Report sent. Thank you.")
                : L10n.tr("Still not sent. Codync will try again.")
            await loadReports()
        } catch {
            self.error = error.localizedDescription
        }
        busy = .idle
    }

    private func loadReports() async {
        guard let store else { return }
        do {
            reports = try await store.problemReports()
        } catch {
            // A host older than reports simply shows none.
        }
    }

    /// A screenshot the host accepts over the encrypted channel: JPEG, at most 512 KB.
    private func compressed(_ data: Data) -> Data? {
        guard let image = UIImage(data: data) else { return nil }
        let limit = 512 * 1024
        if data.count <= limit, data.starts(with: Data([0x89, 0x50, 0x4e, 0x47])) || data.starts(with: Data([0xff, 0xd8])) {
            return data
        }
        var quality = 0.8
        while quality >= 0.25 {
            if let jpeg = image.jpegData(compressionQuality: quality), jpeg.count <= limit { return jpeg }
            quality -= 0.1
        }
        return image.jpegData(compressionQuality: 0.2)
    }
}

private enum ReportProblemError: Error { case unreadable }
