package com.codync.android.core

/**
 * The same saved view across computers, merged by id with each computer's count added. A view one computer has and
 * another doesn't is kept once; deleting it everywhere leaves nothing to merge (`RosterViewsModel`).
 */
fun mergeRosterViews(pages: List<List<RosterView>>): List<RosterView> {
    val merged = LinkedHashMap<String, RosterView>()
    for (view in pages.flatten()) {
        val found = merged[view.id]
        merged[view.id] = if (found == null) view else found.copy(count = (found.count ?: 0) + (view.count ?: 0))
    }
    return merged.values.sortedBy { it.name.lowercase() }
}
