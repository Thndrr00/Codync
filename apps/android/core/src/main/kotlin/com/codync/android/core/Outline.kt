package com.codync.android.core

import kotlinx.serialization.Serializable

@Serializable
data class OutlineTool(val kind: String = "other", val title: String = "", val status: String = "completed")

@Serializable
data class OutlineArtifact(val id: String, val title: String = "Artifact")

@Serializable
data class OutlineTurn(
    val turn: Long = 0,
    val title: String = "",
    val entryId: String? = null,
    val lastEntryId: String? = null,
    val startedAt: Long = 0,
    val endedAt: Long = 0,
    val durationMs: Long = 0,
    val status: String = "done",
    val userMessages: Int = 0,
    val agentReplies: Int = 0,
    val tools: List<OutlineTool> = emptyList(),
    val artifacts: List<OutlineArtifact> = emptyList(),
    val approvals: Int = 0,
    val pendingApprovals: Int = 0,
    val errors: List<String> = emptyList(),
)

@Serializable
data class OutlineTotals(
    val turns: Int = 0,
    val durationMs: Long = 0,
    val tools: Int = 0,
    val artifacts: Int = 0,
    val approvals: Int = 0,
    val errors: Int = 0,
)

@Serializable
data class ConversationOutline(
    val turns: List<OutlineTurn> = emptyList(),
    val totals: OutlineTotals = OutlineTotals(),
)

fun outlineDuration(milliseconds: Long): String {
    val seconds = (milliseconds / 1000).coerceAtLeast(0)
    val hours = seconds / 3600
    val minutes = (seconds % 3600) / 60
    return if (hours > 0) "%d:%02d:%02d".format(hours, minutes, seconds % 60)
    else "%d:%02d".format(minutes, seconds % 60)
}
