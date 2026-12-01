import Foundation
import Testing
@testable import CodyncKit

struct AccountArchiveTests {
    @Test func previewCountsEverySectionAndItem() throws {
        let data = Data(
            #"{"exportedAt":1,"notice":"Routines start off.","sections":[{"section":"bots","new":1,"same":0,"conflicts":1,"unavailable":0,"imported":1,"items":[{"title":"Reviewer","status":"conflict","detail":"Uses the bot already here with this name"}]}]}"#
                .utf8
        )
        let preview = try JSONDecoder().decode(AccountImportPreview.self, from: data)
        #expect(preview.sections.first?.section == "bots")
        #expect(preview.sections.first?.conflicts == 1)
        #expect(preview.sections.first?.items.first?.status == "conflict")
        #expect(preview.notice.contains("start off"))
    }
    @Test func reportKeepsFailuresBesideCounts() throws {
        let data = Data(
            #"{"sections":[{"section":"memory","imported":2,"skipped":1}],"failed":[{"section":"artifacts","title":"Deck","error":"Its bot wasn't imported"}]}"#
                .utf8
        )
        let report = try JSONDecoder().decode(AccountImportReport.self, from: data)
        #expect(report.sections.first?.imported == 2)
        #expect(report.failed.first?.title == "Deck")
    }
}
