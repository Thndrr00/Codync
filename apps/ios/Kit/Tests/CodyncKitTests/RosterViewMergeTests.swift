import Testing
@testable import CodyncKit

@Suite("Saved roster views across computers")
struct RosterViewMergeTests {
    private func view(_ id: String, count: Int?, name: String = "Reviewers") -> RosterView {
        RosterView(id: id, name: name, filter: .attention, count: count)
    }

    @Test func theSameIdOnTwoComputersIsOneRowWithBothCounts() {
        let merged = RosterView.merge([[view("v1", count: 2)], [view("v1", count: 3)]])
        #expect(merged.count == 1)
        #expect(merged[0].id == "v1")
        #expect(merged[0].count == 5)
    }

    @Test func differentIdsStaySeparateRowsAndACountlessComputerAddsNothing() {
        let merged = RosterView.merge([[view("v1", count: 1, name: "Mine")], [view("v2", count: 2, name: "Theirs")]])
        #expect(merged.map(\.id).sorted() == ["v1", "v2"])
        #expect(merged.filter { $0.id == "v1" }[0].count == 1)
        #expect(RosterView.merge([[view("v1", count: 1)], []]).count == 1)
        #expect(RosterView.merge([[], []]).isEmpty)
    }

    @Test func aDeletedViewLeavesNothingToMerge() {
        // The delete reaches every computer, so once both answer with their new lists the row is gone. Until then
        // a computer that still has it keeps showing it, merged with the one that already dropped it.
        #expect(RosterView.merge([[view("v1", count: 1)], []]).count == 1, "one computer still holds it")
        #expect(RosterView.merge([[], []]).isEmpty, "every computer dropped it")
    }
}
