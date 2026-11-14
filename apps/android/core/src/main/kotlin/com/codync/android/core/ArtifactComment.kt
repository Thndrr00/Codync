package com.codync.android.core

import kotlinx.serialization.Serializable

/** An anchored comment on an artifact (`artifactComments`): what to change at one node, named by a CSS selector. */
@Serializable data class ArtifactComment(
    val id: String,
    val selector: String = "",
    val text: String = "",
    /** When it was written (epoch ms). */
    val at: Long = 0,
)
