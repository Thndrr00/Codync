import Foundation

/// One row of a side-by-side diff: the line on each side, and which side changed. A missing side is the gap opposite
/// an added or removed line.
public struct ArtifactDiffRow: Sendable, Hashable, Identifiable {
    public enum Kind: Sendable, Hashable { case same, add, remove, change }
    public var id: Int
    public var left: Int?
    public var right: Int?
    public var leftText: String?
    public var rightText: String?
    public var kind: Kind
}

/// The two ends and the first changed lines of a very long document: a full table would be too much to draw.
private let maxLines = 1200
private let maxCells = 400_000

/// A line diff of two versions of an artifact's HTML. Long documents compare what both ends share and mark the
/// changed middle as a block, so a 5 MiB artifact doesn't build a million rows.
public func artifactLineDiff(_ before: String, _ after: String) -> (rows: [ArtifactDiffRow], truncated: Bool) {
    let a = before.components(separatedBy: "\n")
    let b = after.components(separatedBy: "\n")
    guard a.count <= maxLines, b.count <= maxLines, a.count * b.count <= maxCells else { return blocks(a, b) }
    var table = Array(repeating: Array(repeating: 0, count: b.count + 1), count: a.count + 1)
    for i in stride(from: a.count - 1, through: 0, by: -1) {
        for j in stride(from: b.count - 1, through: 0, by: -1) {
            table[i][j] = a[i] == b[j] ? table[i + 1][j + 1] + 1 : max(table[i + 1][j], table[i][j + 1])
        }
    }
    var rows: [ArtifactDiffRow] = []
    var i = 0
    var j = 0
    while i < a.count || j < b.count {
        if i < a.count, j < b.count, a[i] == b[j] {
            rows.append(ArtifactDiffRow(id: rows.count, left: i + 1, right: j + 1, leftText: a[i], rightText: b[j], kind: .same))
            i += 1
            j += 1
        } else if j < b.count, i >= a.count || table[i][j + 1] >= table[i + 1][j] {
            rows.append(ArtifactDiffRow(id: rows.count, right: j + 1, rightText: b[j], kind: .add))
            j += 1
        } else {
            rows.append(ArtifactDiffRow(id: rows.count, left: i + 1, leftText: a[i], kind: .remove))
            i += 1
        }
    }
    return (pair(rows), false)
}

private func blocks(_ a: [String], _ b: [String]) -> (rows: [ArtifactDiffRow], truncated: Bool) {
    var start = 0
    while start < a.count, start < b.count, a[start] == b[start] { start += 1 }
    var end = 0
    while end < a.count - start, end < b.count - start, a[a.count - 1 - end] == b[b.count - 1 - end] { end += 1 }
    var rows: [ArtifactDiffRow] = []
    for i in 0..<start {
        rows.append(ArtifactDiffRow(id: rows.count, left: i + 1, right: i + 1, leftText: a[i], rightText: b[i], kind: .same))
    }
    let leftEnd = a.count - end
    let rightEnd = b.count - end
    let middle = max(leftEnd - start, rightEnd - start)
    for i in 0..<min(middle, maxLines) {
        let left = start + i < leftEnd ? start + i : nil
        let right = start + i < rightEnd ? start + i : nil
        rows.append(ArtifactDiffRow(id: rows.count,
                                    left: left.map { $0 + 1 }, right: right.map { $0 + 1 },
                                    leftText: left.map { a[$0] }, rightText: right.map { b[$0] }, kind: .change))
    }
    if middle > maxLines {
        let note = "\(middle - maxLines) more changed lines"
        rows.append(ArtifactDiffRow(id: rows.count, leftText: note, rightText: note, kind: .change))
    }
    for i in 0..<end {
        let left = a.count - end + i
        let right = b.count - end + i
        rows.append(ArtifactDiffRow(id: rows.count, left: left + 1, right: right + 1, leftText: a[left], rightText: b[right], kind: .same))
    }
    return (rows, true)
}

/// A removed line followed by an added one reads as a changed line: one row with both sides.
private func pair(_ rows: [ArtifactDiffRow]) -> [ArtifactDiffRow] {
    var paired: [ArtifactDiffRow] = []
    var i = 0
    while i < rows.count {
        let row = rows[i]
        if row.kind == .remove, i + 1 < rows.count, rows[i + 1].kind == .add {
            let next = rows[i + 1]
            paired.append(ArtifactDiffRow(id: paired.count, left: row.left, right: next.right,
                                         leftText: row.leftText, rightText: next.rightText, kind: .change))
            i += 2
        } else {
            paired.append(ArtifactDiffRow(id: paired.count, left: row.left, right: row.right,
                                         leftText: row.leftText, rightText: row.rightText, kind: row.kind))
            i += 1
        }
    }
    return paired
}
