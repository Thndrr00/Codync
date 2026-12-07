package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class RosterViewMergeTest {
    private fun view(id: String, count: Int?, name: String = "Reviewers") =
        RosterView(id = id, name = name, filter = RosterViewFilter.Attention, count = count)

    @Test fun theSameIdOnTwoComputersIsOneRowWithBothCounts() {
        val merged = mergeRosterViews(listOf(listOf(view("v1", 2)), listOf(view("v1", 3))))
        assertEquals(1, merged.size)
        assertEquals("v1", merged[0].id)
        assertEquals(5, merged[0].count ?: 0)
    }

    @Test fun differentIdsStaySeparateRowsAndACountlessComputerAddsNothing() {
        val merged = mergeRosterViews(listOf(listOf(view("v1", 1, "Mine")), listOf(view("v2", 2, "Theirs"))))
        assertEquals(listOf("v1", "v2"), merged.map { it.id }.sorted())
        assertEquals(1, mergeRosterViews(listOf(listOf(view("v1", 1)), emptyList())).size)
        assertTrue(mergeRosterViews(listOf(emptyList(), emptyList())).isEmpty())
    }

    @Test fun aDeletedViewLeavesNothingToMerge() {
        // The delete reaches every computer, so once both answer with their new lists the row is gone. Until
        // then a computer that still has it keeps showing it.
        assertEquals(1, mergeRosterViews(listOf(listOf(view("v1", 1)), emptyList())).size)
        assertTrue(mergeRosterViews(listOf(emptyList(), emptyList())).isEmpty())
    }
}
