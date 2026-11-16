package com.codync.android.core

import kotlinx.serialization.Serializable

/** A question a bot posted as a card (`ask_questions`). */
@Serializable data class ChatQuestion(
    val id: String,
    val prompt: String,
    val options: List<String> = emptyList(),
    val allowOther: Boolean = false,
)

/** One answer to a questions card, sent with `answerQuestions`. */
@Serializable data class QuestionsAnswer(val id: String, val answer: String)
