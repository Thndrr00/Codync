import CodyncKit
import Foundation

/// Where the restore wizard stands. A computer without the backup key asks for the recovery code
/// first: a restore could not open the backup otherwise, and the host never makes a key to open
/// someone else's backup (`docs/features/cloud-backup.md`).
enum RestoreStep {
    /// No backup chosen yet.
    case choose
    /// The backup key is missing: the recovery code comes first.
    case key
    /// The chosen backup has not been previewed.
    case preview
    /// The chosen backup was previewed and can be restored.
    case restore
}

extension BackupStatus {
    /// The wizard's next step for `selected`, with `previewed` the backup a preview belongs to.
    func restoreStep(selected: String, previewed: String?) -> RestoreStep {
        if selected.isEmpty { return .choose }
        if keyFingerprint == nil { return .key }
        return previewed == selected ? .restore : .preview
    }
}

extension BackupRecord {
    /// The size as a person reads it (`ByteCountFormatter`, as the rest of the app shows file sizes).
    var sizeText: String {
        ByteCountFormatter.string(fromByteCount: size, countStyle: .file)
    }
}
