import Foundation
import Testing
@testable import CodyncKit
@testable import CodyncUI

/// The restore wizard asks for the backup key before it can preview or restore.
struct BackupWizardTests {
    @Test func aKeyOnThisComputerGoesStraightToThePreview() {
        let status = Self.status(key: "abcd1234")
        #expect(status.restoreStep(selected: "", previewed: nil) == RestoreStep.choose)
        #expect(status.restoreStep(selected: "bkp-1", previewed: nil) == RestoreStep.preview)
        #expect(status.restoreStep(selected: "bkp-1", previewed: "bkp-1") == RestoreStep.restore)
    }

    @Test func aComputerWithoutAKeyAsksForTheRecoveryCodeFirst() {
        let status = Self.status(key: nil)
        #expect(status.restoreStep(selected: "bkp-1", previewed: nil) == RestoreStep.key)
        #expect(status.restoreStep(selected: "bkp-1", previewed: "bkp-1") == RestoreStep.key,
                "a preview from an earlier key can't skip the step")
    }

    @Test func aPreviewOfAnotherBackupDoesNotCarryOver() {
        #expect(Self.status(key: "abcd1234").restoreStep(selected: "bkp-2", previewed: "bkp-1") == RestoreStep.preview)
    }

    private static func status(key: String?) -> BackupStatus {
        BackupStatus(enabled: true, cadence: "daily", hour: 3, weekday: 1, lastRunAt: nil, nextRunAt: nil,
                     lastError: nil, lastErrorAt: nil, retryAt: nil, keyFingerprint: key, cloudReady: true,
                     backups: [], notice: "", restoreNotice: "")
    }
}
