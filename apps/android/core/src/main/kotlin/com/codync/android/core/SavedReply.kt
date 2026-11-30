package com.codync.android.core

import kotlinx.serialization.Serializable

@Serializable data class SavedReply(val id: String, val botId: String? = null, val name: String, val text: String)
@Serializable data class SavedRepliesAnswer(val replies: List<SavedReply>)
