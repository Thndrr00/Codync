package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.ChatQuestion
import com.codync.android.core.Entry
import com.codync.android.core.QuestionsAnswer
import com.codync.android.design.*
import com.kyant.shapes.Capsule
import com.kyant.shapes.RoundedRectangle
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive

/** A bot's questions in the chat (`ask_questions`): pick one answer per question, then send them as one
 * message (iOS `QuestionsCard`). Once answered, the card shows what the user chose. */
@Composable internal fun QuestionsCard(entry: Entry, store: AppStore) {
    val questions = questionsOf(entry)
    val answers = answersOf(entry)
    val answered = entry.data.text("status") == "answered"
    var picks by remember(entry.id) { mutableStateOf(emptyMap<String, String>()) }
    var others by remember(entry.id) { mutableStateOf(emptyMap<String, String>()) }
    var sending by remember(entry.id) { mutableStateOf(false) }
    var error by remember(entry.id) { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    fun answer(question: ChatQuestion): String? =
        others[question.id]?.trim()?.takeIf { it.isNotEmpty() } ?: picks[question.id]
    Column(Modifier.widthIn(max = 460.dp).clip(RoundedRectangle(18.dp)).background(Palette.bubbleAgent)
        .padding(14.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Symbol("bubble.left.and.bubble.right", size = 15.dp, tint = Palette.text)
            Text(tr("A few questions"), style = Type.subheadline.bold, color = Palette.text)
        }
        for (question in questions) Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(question.prompt, style = Type.subheadline, color = Palette.text)
            if (answered) Text(answers[question.id] ?: tr("No answer"), style = Type.subheadline, color = Palette.secondary)
            else {
                for (option in question.options) {
                    val chosen = picks[question.id] == option
                    if (chosen) PrimaryButton({ picks = picks + (question.id to option); others = others - question.id },
                        Modifier.fillMaxWidth()) { Text(option, maxLines = 2, overflow = TextOverflow.Ellipsis) }
                    else SecondaryButton({ picks = picks + (question.id to option); others = others - question.id },
                        Modifier.fillMaxWidth()) { Text(option, maxLines = 2, overflow = TextOverflow.Ellipsis) }
                }
                if (question.allowOther) Row(Modifier.fillMaxWidth().clip(Capsule()).background(Palette.bubbleUser)
                    .padding(horizontal = 14.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                    PlainTextField(others[question.id].orEmpty(), { text ->
                        others = others + (question.id to text)
                        if (text.isNotBlank()) picks = picks - question.id
                    }, Modifier.weight(1f), tr("Another answer"), singleLine = true)
                }
            }
        }
        if (!answered) {
            val complete = questions.isNotEmpty() && questions.all { answer(it) != null }
            PrimaryButton({
                if (sending) return@PrimaryButton
                sending = true
                error = null
                scope.launch {
                    error = store.answerQuestions(entry, questions.mapNotNull { q ->
                        answer(q)?.let { QuestionsAnswer(q.id, it) }
                    })
                    sending = false
                }
            }, enabled = complete && !sending) {
                Text(if (sending) tr("Sending…") else tr("Send answers"), maxLines = 1)
            }
        }
        error?.let { Text(it, style = Type.caption, color = Palette.danger) }
    }
}

private fun questionsOf(entry: Entry): List<ChatQuestion> =
    (entry.data["questions"] as? JsonArray)?.mapNotNull { item ->
        val obj = item as? JsonObject ?: return@mapNotNull null
        ChatQuestion(
            id = obj.text("id") ?: return@mapNotNull null,
            prompt = obj.text("prompt").orEmpty(),
            options = (obj["options"] as? JsonArray)?.mapNotNull { it.jsonPrimitive.contentOrNull }.orEmpty(),
            allowOther = obj["allowOther"]?.jsonPrimitive?.booleanOrNull == true,
        )
    }.orEmpty()

private fun answersOf(entry: Entry): Map<String, String> {
    val list = (entry.data["answers"] as? JsonArray)?.mapNotNull { it as? JsonObject }.orEmpty()
    return list.mapNotNull { obj -> obj.text("id")?.let { id -> id to obj.text("answer").orEmpty() } }.toMap()
}
