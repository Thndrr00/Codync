import CodyncKit
import Foundation

extension BotStore {
    /// The reports this computer kept, newest first.
    public func problemReports() async throws -> [ProblemReport] {
        try await ready().problemReports()
    }

    /// Exactly what `submitProblemReport` will send, so the sheet can show it first.
    public func problemReportPreview(
        description: String,
        includeErrors: Bool,
        includeLog: Bool,
        screenshot: String? = nil,
        botId: String? = nil,
        entryId: String? = nil
    ) async throws -> ProblemReportPreview {
        try await ready().problemReportPreview(
            description: description,
            includeErrors: includeErrors,
            includeLog: includeLog,
            screenshot: screenshot,
            botId: botId,
            entryId: entryId)
    }

    @discardableResult
    public func submitProblemReport(
        description: String,
        includeErrors: Bool,
        includeLog: Bool,
        screenshot: String? = nil,
        botId: String? = nil,
        entryId: String? = nil
    ) async throws -> ProblemReport {
        try await ready().submitProblemReport(
            description: description,
            includeErrors: includeErrors,
            includeLog: includeLog,
            screenshot: screenshot,
            botId: botId,
            entryId: entryId)
    }

    /// Tries a failed report again now, with the content the person previewed.
    public func retryProblemReport(id: String) async throws -> ProblemReport {
        try await ready().retryProblemReport(id: id)
    }
}
