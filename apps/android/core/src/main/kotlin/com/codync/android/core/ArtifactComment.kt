package com.codync.android.core

import kotlinx.serialization.Serializable

/** An anchored comment on an artifact (`artifactComments`): what to change at one node, named by a CSS selector. */
@Serializable data class ArtifactComment(
    val id: String,
    val selector: String = "",
    val text: String = "",
    /** A cropped PNG of the node is stored beside the artifact's HTML (`readArtifactCommentShot`). */
    val shot: Boolean = false,
    /** When it was written (epoch ms). */
    val at: Long = 0,
)
