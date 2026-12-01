package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** A named side conversation of one bot, with its own session (`branches`). */
@Serializable
data class Branch(
    val id: String,
    val botId: String = "",
    val name: String = "Branch",
    val color: String = "blue",
    val state: BranchState = BranchState.Open,
    val parentEntryId: String? = null,
    val parentSeq: Long = 0,
    val parentText: String = "",
    val createdAt: Long = 0,
    val updatedAt: Long = 0,
    val mergedAt: Long? = null,
    val summary: String = "",
) {
    val threadId: String get() = "branch:$id"
    val isOpen: Boolean get() = state == BranchState.Open || state == BranchState.Working || state == BranchState.Waiting
    val stateTitle: String get() = when (state) {
        BranchState.Open -> "Open"
        BranchState.Working -> "Working"
        BranchState.Waiting -> "Needs you"
        BranchState.Merged -> "Brought back"
        BranchState.Archived -> "Archived"
    }
}

@Serializable
enum class BranchState {
    @SerialName("open") Open,
    @SerialName("working") Working,
    @SerialName("waiting") Waiting,
    @SerialName("merged") Merged,
    @SerialName("archived") Archived,
}

@Serializable data class BranchesAnswer(val branches: List<Branch> = emptyList())
@Serializable data class BranchAnswer(val branch: Branch)
@Serializable data class BranchThreadAnswer(val entries: List<Entry> = emptyList(), val branch: Branch? = null)

val BranchColors = listOf("blue", "violet", "green", "orange", "red", "cyan", "yellow", "magenta")
