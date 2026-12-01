package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** The unified attention inbox (`attentionInbox`). */
@Serializable
enum class AttentionKind {
    @SerialName("approval") Approval,
    @SerialName("question") Question,
    @SerialName("failure") Failure,
    @SerialName("routine") Routine,
    @SerialName("review") Review;

    val title: String get() = when (this) {
        Approval -> "Approvals"
        Question -> "Questions"
        Failure -> "Failures"
        Routine -> "Routines"
        Review -> "Reviews"
    }

    val symbol: String get() = when (this) {
        Approval -> "checkmark.shield"
        Question -> "questionmark.bubble"
        Failure -> "exclamationmark.triangle"
        Routine -> "clock.arrow.circlepath"
        Review -> "doc.text.magnifyingglass"
    }
}

@Serializable
enum class AttentionAction {
    @SerialName("approve") Approve,
    @SerialName("reject") Reject,
    @SerialName("snooze") Snooze,
    @SerialName("wake") Wake,
    @SerialName("retry") Retry;

    val title: String get() = when (this) {
        Approve -> "Approve"
        Reject -> "Reject"
        Snooze -> "Snooze"
        Wake -> "Wake"
        Retry -> "Retry"
    }
}

@Serializable
data class AttentionItem(
    val key: String,
    val kind: AttentionKind = AttentionKind.Question,
    val botId: String = "",
    val botName: String = "",
    val title: String = "",
    val detail: String = "",
    val since: Long = 0,
    val entryId: String? = null,
    val threadId: String? = null,
    val artifactId: String? = null,
    val snoozedUntil: Long? = null,
    val actions: List<AttentionAction> = emptyList(),
) {
    val isSnoozed: Boolean get() = snoozedUntil != null
}

@Serializable
data class AttentionPage(
    val items: List<AttentionItem> = emptyList(),
    val counts: Map<String, Int> = emptyMap(),
    val total: Int = 0,
    val snoozed: Int = 0,
)

@Serializable
data class AttentionResult(val key: String, val ok: Boolean, val error: String? = null)

@Serializable
data class AttentionActionAnswer(val results: List<AttentionResult> = emptyList())

/** The `attentionInbox` filter: every empty part means "everything awake". */
@Serializable
data class AttentionFilter(
    val kinds: List<AttentionKind> = emptyList(),
    val botIds: List<String> = emptyList(),
    val minAgeMs: Long = 0,
    val snoozed: Boolean = false,
) {
    companion object {
        val ages = listOf(0L, 3_600_000L, 86_400_000L)
        fun ageTitle(value: Long): String = when (value) {
            3_600_000L -> "Over 1 hour"
            86_400_000L -> "Over 1 day"
            else -> "Any age"
        }
    }
}
