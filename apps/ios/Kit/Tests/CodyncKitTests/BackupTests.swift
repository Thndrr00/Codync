import Foundation
import Testing
import CodyncKit
@testable import CodyncUI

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
        #expect(status.failure == nil, "an older host without lastError reads as nothing wrong")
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

    @Test func aFailedScheduleKeepsWhyAndWhenItRetries() throws {
        let data = Data(
            #"{"enabled":true,"cadence":"daily","hour":3,"weekday":1,"lastRunAt":10,"nextRunAt":20,"lastError":"the Codync cloud is unreachable","lastErrorAt":30,"retryAt":40,"keyFingerprint":"abcd","cloudReady":true,"backups":[],"notice":"","restoreNotice":""}"#
                .utf8
        )
        let status = try JSONDecoder().decode(BackupStatus.self, from: data)
        #expect(status.lastError == "the Codync cloud is unreachable")
        #expect(status.lastErrorAt == 30)
        #expect(status.retryAt == 40)
        #expect(status.failure?.reason == "the Codync cloud is unreachable")
        #expect(status.failure?.retryAt == 40)
    }

    @Test func aFailureFromAManualRunShowsWithNoRetry() throws {
        let data = Data(
            #"{"enabled":false,"cadence":"daily","hour":3,"weekday":1,"lastError":"This account is too large for a cloud backup","lastErrorAt":5,"keyFingerprint":"abcd","cloudReady":true,"backups":[],"notice":"","restoreNotice":""}"#
                .utf8
        )
        let status = try JSONDecoder().decode(BackupStatus.self, from: data)
        #expect(status.failure?.reason == "This account is too large for a cloud backup")
        #expect(status.failure?.retryAt == nil)
    }

    @Test func recoveringAKeySaysWhetherABackupProvedIt() throws {
        let proven = try JSONDecoder().decode(BackupKeyRecovered.self, from: Data(#"{"keyFingerprint":"abcd1234","checked":true}"#.utf8))
        #expect(proven.checked)
        let accepted = try JSONDecoder().decode(BackupKeyRecovered.self, from: Data(#"{"keyFingerprint":"abcd1234"}"#.utf8))
        #expect(!accepted.checked, "a new install with no backup yet takes the code unproven")
    }
}
