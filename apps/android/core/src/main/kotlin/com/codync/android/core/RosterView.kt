package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** The status filter a saved roster view uses. */
@Serializable
enum class RosterViewFilter {
    @SerialName("all") All,
    @SerialName("unread") Unread,
    @SerialName("attention") Attention,
    @SerialName("working") Working,
    @SerialName("pinned") Pinned;

    val title: String get() = when (this) {
        All -> "All"
        Unread -> "Unread"
        Attention -> "Needs attention"
        Working -> "Working"
        Pinned -> "Pinned"
    }
}

/** A saved roster view on this device, with the number of bots it matches now. */
@Serializable
data class RosterView(
    val id: String = "",
    val name: String,
    val filter: RosterViewFilter = RosterViewFilter.All,
    val model: String? = null,
    val section: String? = null,
    val computerId: String? = null,
    val count: Int? = null,
)

@Serializable data class RosterViewsAnswer(val views: List<RosterView> = emptyList())
