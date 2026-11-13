package com.codync.android.core

import kotlinx.serialization.Serializable

/** One of the host's design systems (`designSystems`): the look a bot's visual work follows. */
@Serializable data class DesignSystem(
    val id: String,
    val name: String,
    val description: String = "",
    val swatch: DesignSwatch = DesignSwatch(),
)

/** The colors a client shows for a design system in its picker. */
@Serializable data class DesignSwatch(
    val background: String = "",
    val surface: String = "",
    val text: String = "",
    val accent: String = "",
)
