package com.codync.android.core

import kotlinx.serialization.Serializable

/** Read-only, allowlisted studio metadata; requests use opaque file/version handles. */
@Serializable data class StudioBrowserPage(
    val title: String,
    val items: List<Item> = emptyList(),
    val content: String? = null,
) {
    @Serializable data class Item(val id: String, val label: String, val detail: String, val request: Map<String, String>)
}
