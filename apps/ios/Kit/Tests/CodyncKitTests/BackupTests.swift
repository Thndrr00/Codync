import Foundation
import Testing
@testable import CodyncKit

struct BackupTests {
    @Test func statusKeepsTheScheduleKeyAndRecords() throws {
        let data = Data(
            #"{"enabled":true,"cadence":"weekly","hour":3,"weekday":1,"lastRunAt":10,"nextRunAt":20,"keyFingerprint":"abcd","cloudReady":true,"backups":[{"id":"bkp-1","sha256":"ff","size":2048,"createdAt":10}],"notice":"Encrypted.","restoreNotice":"Preview first."}"#
                .utf8
        )
        let status = try JSONDecoder().decode(BackupStatus.self, from: data)
        #expect(status.cadence == "weekly")
        #expect(status.backups.first?.id == "bkp-1")
        #expect(status.backups.first?.size == 2048)
    }
    @Test func aCloudThatIsNotReadySaysSo() throws {
        let data = Data(
            #"{"enabled":false,"cadence":"daily","hour":3,"weekday":1,"lastRunAt":null,"nextRunAt":null,"keyFingerprint":null,"cloudReady":false,"backups":[],"notice":"","restoreNotice":""}"#
                .utf8
        )
        let status = try JSONDecoder().decode(BackupStatus.self, from: data)
        #expect(!status.cloudReady)
        #expect(status.backups.isEmpty)
    }
}
