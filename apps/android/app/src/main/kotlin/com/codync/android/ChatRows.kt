package com.codync.android

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.codync.android.core.*
import com.codync.android.design.*
import com.kyant.shapes.Capsule
import com.kyant.shapes.RoundedRectangle
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull

/** OpenBot 010: branch only from the newest final answer, and never while the bot is still working. */
internal fun branchAllowed(entry: Entry, last: Entry?, status: String): Boolean =
    entry.kind == "agent" && entry.isReplyable &&
        entry.data["final"]?.jsonPrimitive?.booleanOrNull == true &&
        last?.id == entry.id && status != "working"

/** One row of a conversation, as iOS `ChatItem` builds them. */
internal sealed interface ChatItem {
    val id: String
    data class Separator(override val id: String, val at: Long) : ChatItem
    /** The line above the first message unread when the chat opened. */
    data class NewLine(override val id: String) : ChatItem
    data class Message(override val id: String, val entry: Entry, val groupStart: Boolean) : ChatItem
    data class Pending(override val id: String, val send: PendingSend, val groupStart: Boolean,
        /** Wait[s] behind an earlier message that did not go (OpenBot triage-17727). */
        val heldBehindUnsent: Boolean = false) : ChatItem
    /** Consecutive bot-to-bot exchanges with one peer, as one line. */
    data class Exchanges(override val id: String, val group: BotExchangeGroup) : ChatItem
}

/** `items` with the NEW line above the first message newer than the read mark. */
internal fun withUnreadLine(items: List<ChatItem>, unreadMark: Long?): List<ChatItem> {
    if (unreadMark == null) return items
    val first = items.firstOrNull { it is ChatItem.Message && it.entry.rev > unreadMark } ?: return items
    return buildList { for (item in items) { if (item === first) add(ChatItem.NewLine("new-${item.id}")); add(item) } }
}

/** Chat-visible entries plus time separators (gaps over an hour) and author grouping. While the bot is [busy], queued
 *  messages wait above the composer instead ([queuedMessages]); the send each came from doesn't show again either. */
internal fun chatItems(entries: List<Entry>, pending: List<PendingSend>, busy: Boolean = false): List<ChatItem> {
    val out = mutableListOf<ChatItem>()
    var last: Long? = null
    var author: String? = null
    // Exchanges with the same peer in a row collapse into one line; anything shown in between ends the run.
    val units = mutableListOf<Pair<Long, Any>>()
    var run = mutableListOf<BotExchange>()
    fun flush() { if (run.isNotEmpty()) { units += run.first().createdAt to BotExchangeGroup(run); run = mutableListOf() } }
    for (entry in if (busy) entries.filterNot(Entry::isQueued) else entries) {
        val exchange = BotExchange.of(entry)
        if (exchange == null) { flush(); units += entry.createdAt to entry; continue }
        if (run.isNotEmpty() && run.last().peerId != exchange.peerId) flush()
        run += exchange
    }
    flush()
    val slots = units + pending.filter { send -> entries.none { it.clientNonce == send.nonce } }.map { it.createdAt to it }
    for ((at, slot) in slots.sortedBy { it.first }) {
        val id = when (slot) { is Entry -> slot.clientNonce?.takeIf { slot.kind == "user" && it.isNotEmpty() }?.let { "user-$it" } ?: slot.id
            is BotExchangeGroup -> "x-" + slot.id
            else -> "user-" + (slot as PendingSend).nonce }
        if (last == null || at - last > 3_600_000) { out += ChatItem.Separator("sep-$id", at); author = null }
        last = at
        when (slot) {
            is Entry -> {
                val who = when (slot.kind) {
                    "user" -> "user:" + slot.person?.key.orEmpty()
                    "agent" -> "agent:" + slot.data.text("author").orEmpty()
                    else -> slot.kind
                }
                out += ChatItem.Message(id, slot, who != author)
                author = if (slot.kind == "user" || slot.kind == "agent") who else null
            }
            is PendingSend -> {
                out += ChatItem.Pending(id, slot, author != "user", heldByUnsent(slot, pending))
                author = "user"
            }
            is BotExchangeGroup -> { out += ChatItem.Exchanges(id, slot); author = null }
        }
    }
    return out
}

/** A chat's time separator: Today 3:27 AM. */
@Composable internal fun TimeSeparator(at: Long) {
    Text(RelativeTime.separator(at), Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 6.dp), style = Type.chatFootnote,
        color = Palette.tertiary, textAlign = TextAlign.Center)
}

/** The line above the first message unread when the chat opened; it grows in from its label. */
@Composable internal fun NewLineRow(color: Color?) {
    val grow = remember { Animatable(0f) }
    LaunchedEffect(Unit) { grow.animateTo(1f, Motion.spring(0.5f)) }
    val tint = color ?: Palette.secondary
    Row(Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 4.dp).semantics { contentDescription = "New messages" },
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("NEW", Modifier.graphicsLayer { alpha = grow.value }, style = Type.caption2.bold, color = tint)
        Box(Modifier.weight(1f).height(1.dp).background(tint)
            .graphicsLayer { scaleX = grow.value; transformOrigin = TransformOrigin(0f, .5f) })
    }
}

/** One chat-visible entry, with what can be done to it. `reply` quotes it in the composer; `openArtifact` opens an artifact card's artifact. */
@Composable internal fun ChatRow(entry: Entry, groupStart: Boolean, chat: Bot?, state: AppState, store: AppStore,
    openTrace: () -> Unit, reply: (() -> Unit)?, connect: ConnectionRequestActions, thread: String? = null, openArtifact: (OpenArtifact) -> Unit = {}) {
    val group = chat?.kind == "group"
    val compact = LocalUiDensity.current == UiDensity.Compact
    val topGroupGap = if (compact) 8.dp else 12.dp
    val topSameGap = if (compact) 2.dp else 4.dp
    val haptics = LocalCodyncHaptics.current
    // The message picked to send on to another chat, and the speed sheet.
    var forwardEntry by remember { mutableStateOf<Entry?>(null) }
    var showSpeeds by remember { mutableStateOf(false) }
    val speeds: (() -> Unit)? = { showSpeeds = true }
    val forward: (() -> Unit)? = if (entry.text.isNotBlank() || entry.files.isNotEmpty() || entry.data["attachments"]?.jsonArray?.isNotEmpty() == true) {
        { forwardEntry = entry }
    } else null
    // In the chat itself a reply can start a thread branched from the last finished turn (OpenBot 010).
    val last = state.entries.lastOrNull { it.botId == entry.botId && it.threadId == entry.threadId }
    val status = state.bots.firstOrNull { it.id == entry.botId }?.status.orEmpty()
    val branch: (() -> Unit)? = if (thread == null && branchAllowed(entry, last, status)) {
        { store.startThread(entry.botId, fromEntryId = entry.id) }
    } else null
    // Tapping a quote opens the quoted message in its context (OpenBot 0.70.0's message jump).
    var quoteContext by remember { mutableStateOf<MessageContextRequest?>(null) }
    val openQuote: (ReplyQuote) -> Unit = { quote -> quoteContext = MessageContextRequest(entry.botId, quote.id, entry.threadId) }
    when (entry.kind) {
        "user" -> Column(Modifier.fillMaxWidth().padding(top = if (groupStart) topGroupGap else topSameGap).animateContentSize(Motion.layoutSize),
            horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (groupStart) entry.person?.takeIf { it.key != store.myKey }?.let { PersonLabel(it) }
            UserBubble(entry, chat, state, store, reply, forward, thread, speeds, branch, openQuote)
            ReactionsRow(entry, store)
            ThreadChip(entry, state) { store.openBot(entry.botId, entry.id) }
            RoutineThreadChip(entry, store)
        }
        "agent" -> Column(Modifier.fillMaxWidth().padding(top = if (groupStart) topGroupGap else topSameGap).animateContentSize(Motion.layoutSize),
            verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (group && groupStart) AuthorLabel(entry.data.text("author"), state)
            AgentBubble(entry, state, store, openTrace, reply, forward, thread, openArtifact, speeds, branch)
            Column(Modifier.padding(start = if (group) 34.dp else 0.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                ReactionsRow(entry, store)
                ThreadChip(entry, state) { store.openBot(entry.botId, entry.id) }
            }
        }
        "permission" -> Column(Modifier.padding(top = topGroupGap), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (group) AuthorLabel(entry.data.text("author"), state)
            PermissionCard(entry, state.computer?.name.orEmpty(), answering = "permission:" + entry.id in state.busy) {
                haptics.perform(CodyncHaptic.PermissionAction)
                store.respond(entry, it)
            }
        }
        else -> if (entry.data["memberQuestion"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            MemberQuestionCard(entry, state, reply)
        } else if (entry.data["takeoverRequest"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            TakeoverRequestCard(entry, state, store)
        } else if (entry.data["pausedTurn"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            PausedTurnCard(entry, state, store)
        } else if (entry.data["passkeyWall"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            PasskeyWallCard(entry, state, store)
        } else if (entry.data["chiefIncident"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            ChiefIncidentCard(entry, state, store)
        } else if (entry.data["botApp"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            BotAppNoticeCard(entry, store)
        } else if (entry.data["connectionRequest"] is JsonObject) Box(Modifier.padding(top = topGroupGap)) {
            ConnectionRequestCard(entry, state, store, connect.openApp, connect.install)
        } else Box(Modifier.padding(top = if (compact) 6.dp else 10.dp)) { NoticeRow(entry, state, store) }
    }
    CodyncSheet(forwardEntry, { forwardEntry = null }) { picked ->
        ForwardSheet(picked, state, store) { forwardEntry = null }
    }
    CodyncSheet(showSpeeds, { showSpeeds = false }) { ReadingSpeedSheet(store) { showSpeeds = false } }
    CodyncSheet(quoteContext, { quoteContext = null }) { shown ->
        MessageContextSheet(store, shown, { quoteContext = null })
    }
}

/** What a connection request in the chat opens. */
internal class ConnectionRequestActions(val openApp: (String, ComposioApp) -> Unit, val install: (String, MarketConnector) -> Unit)

/** Who wrote a message: their avatar and name in their color, or [name] for a bot on another computer. */
@Composable internal fun AuthorLabel(botId: String?, state: AppState, name: String? = null) {
    val bot = state.bots.firstOrNull { it.id == botId }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (bot != null) CharacterAvatar(bot.avatarShape, bot.avatarColor, 26.dp)
        Text(name ?: bot?.name ?: "A deleted bot", style = Type.chatSubheadline.medium,
            color = bot?.let { AvatarPalette.tint(it.avatarColor) } ?: Palette.secondary)
    }
}

/** Who wrote a message from another of your devices: their initials and name in their colour. */
@Composable private fun PersonLabel(person: com.codync.android.core.Person) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        Box(
            Modifier.size(16.dp).clip(CircleShape).background(AvatarPalette.tint(person.color)),
            contentAlignment = Alignment.Center,
        ) {
            Text(person.initials, style = Type.system(8f).bold, color = Palette.onAccent)
        }
        Text(person.name, style = Type.caption.medium, color = AvatarPalette.tint(person.color))
    }
}

/** The menu a message opens on long press: copy, quote, reply in its thread, what the agent did. */
private fun messageMenu(context: android.content.Context, entry: Entry, reply: (() -> Unit)?, trace: (() -> Unit)?, store: AppStore? = null, quote: (() -> Unit)?, forward: (() -> Unit)? = null, speeds: (() -> Unit)? = null, branch: (() -> Unit)? = null) = buildList {
    add(MenuItem("Copy", icon = "square.on.square") {
        context.getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Message", entry.text))
    })
    if (quote != null) add(MenuItem("Quote", icon = "text.bubble", action = quote))
    if (store != null) add(MenuItem(if (entry.pinned != null) "Unpin" else "Pin", icon = if (entry.pinned != null) "pin.slash" else "pin") {
        store.setPinned(entry)
    })
    if (store != null) add(MenuItem("Bookmark", icon = "bookmark") {
        store.command("saveBookmark", body("botId" to entry.botId, "entryId" to entry.id, "preview" to entry.text, "author" to entry.replyQuote.author), "bookmark:" + entry.id)
    })
    if (reply != null) add(MenuItem("Reply", icon = "arrowshape.turn.up.left", action = reply))
    if (branch != null) add(MenuItem("Branch from here", icon = "arrow.triangle.branch", action = branch))
    if (store != null && entry.kind == "agent") {
        add(MenuItem("Mark unread", icon = "envelope.fill") { store.markUnread(entry) })
        if (entry.text.isNotBlank()) {
            val reading = store.messageSpeech?.reading?.value == entry.id
            add(MenuItem(if (reading) "Stop reading" else "Read aloud", icon = if (reading) "stop.fill" else "play.circle") {
                store.readAloud(entry)
            })
            if (speeds != null) add(MenuItem("Reading speed…", icon = "waveform", action = speeds))
        }
    }
    if (forward != null) add(MenuItem("Send to a channel…", icon = "arrowshape.turn.up.right", action = forward))
    if (store != null) add(MenuItem("Delete", icon = "trash") { store.deleteEntry(entry) })
    if (trace != null) add(MenuItem("Show what it did", icon = "list.bullet", action = trace))
}

/**
 * A decided horizontal swipe on a message quotes it for a reply, with the same 64 dp threshold as
 * the iPhone. The bubble follows the finger and springs back; with Reduce Motion the return snaps.
 */
@Composable private fun Modifier.swipeToReply(reply: (() -> Unit)?): Modifier {
    if (reply == null) return this
    val current by rememberUpdatedState(reply)
    val threshold = with(LocalDensity.current) { 64.dp.toPx() }
    val scope = rememberCoroutineScope()
    val offsetX = remember { Animatable(0f) }
    val reduced = reduceMotion()
    fun settle() {
        scope.launch { offsetX.animateTo(0f, if (reduced) snap() else Motion.layout()) }
    }
    return this
        .offset { IntOffset(offsetX.value.roundToInt(), 0) }
        .pointerInput(Unit) {
            detectHorizontalDragGestures(
                onDragStart = { scope.launch { offsetX.stop() } },
                onHorizontalDrag = { change, amount ->
                    change.consume()
                    scope.launch { offsetX.snapTo((offsetX.value + amount).coerceIn(-threshold, threshold)) }
                },
                onDragEnd = {
                    val committed = abs(offsetX.value) >= threshold
                    settle()
                    if (committed) current()
                },
                onDragCancel = { settle() },
            )
        }
}

internal val quickReactions = listOf("👍", "❤️", "😂", "🎉", "👀", "✅")

private fun reactionPick(entry: Entry, store: AppStore) = ReactionPick(quickReactions, entry.reactions) { emoji ->
    store.command("react", body("entryId" to entry.id, "emoji" to emoji), "react:" + entry.id)
}

internal val Entry.reactions: List<String> get() = (data["reactions"] as? JsonArray)?.map { it.jsonPrimitive.content }.orEmpty()

/** The person's bubbles in this chat (Settings › Appearance › Your bubbles). A group and a bot with its own picture keep Classic. */
@Composable private fun yourBubbleColors(chat: Bot?): YourBubbleColors =
    LocalPalette.current.yourBubbles(
        LocalAppearance.current.yourBubbles,
        chat?.takeIf { it.kind != "group" && it.avatarPhoto == null }?.avatarColor,
    )

@Composable private fun UserBubble(entry: Entry, chat: Bot?, state: AppState, store: AppStore, reply: (() -> Unit)?, forward: (() -> Unit)?, thread: String?, speeds: (() -> Unit)?, branch: (() -> Unit)?,
    openQuote: (ReplyQuote) -> Unit = {}) {
    val context = LocalContext.current
    val focus = LocalFocusManager.current
    val attachments = entry.data["attachments"]?.jsonArray?.map { WireJson.decodeFromJsonElement<Attachment>(it) }.orEmpty()
    val colors = yourBubbleColors(chat)
    val fill by animateColorAsState(colors.fill, Motion.morph(), label = "Your bubbles")
    val look = colors.copy(fill = fill)
    Column(Modifier.fillMaxWidth().padding(start = 56.dp), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (attachments.isNotEmpty()) AttachmentList(attachments, entry.botId, state, store)
        ForwardedLabel(entry)
        val quote = entry.replyTo
        if (entry.text.isNotEmpty() || quote != null) Box(Modifier.clip(RoundedRectangle(18.dp)).background(fill).swipeToReply(reply)
            .contextActions(reactions = reactionPick(entry, store), onClick = { focus.clearFocus() }, preview = { SelectionContainer { UserText(entry.text, quote, look) } }) {
                messageMenu(context, entry, reply, null, store, quote = { store.quoteMessage(entry, thread) }, forward = forward, speeds = speeds,
                    branch = branch)
            }) { UserText(entry.text, quote, look, openQuote) }
        SendStatusLine(entry.status, state.bots.firstOrNull { it.id == entry.botId }?.status == "working")
    }
}

/** Said as forwarded from another chat: the author above the copy. */
@Composable private fun ForwardedLabel(entry: Entry) {
    val forwarded = entry.data["forwardedFrom"] as? JsonObject ?: return
    val author = forwarded["author"]?.jsonPrimitive?.contentOrNull ?: return
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        Symbol("arrowshape.turn.up.right", size = 10.dp, tint = Palette.tertiary)
        Text(tr("Forwarded from") + " " + author, style = Type.caption, color = Palette.tertiary, maxLines = 1,
            overflow = TextOverflow.Ellipsis)
    }
}

@Composable private fun UserText(text: String, quote: ReplyQuote? = null, colors: YourBubbleColors? = null, openQuote: (ReplyQuote) -> Unit = {}) {
    val compact = LocalUiDensity.current == UiDensity.Compact
    Column(Modifier.background(colors?.fill ?: Palette.bubbleUser).padding(horizontal = 16.dp, vertical = if (compact) 8.dp else 10.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (quote != null) QuoteLine(quote.text, color = colors?.secondaryInk ?: Palette.secondary, open = { openQuote(quote) })
        if (text.isNotEmpty()) Text(text, style = Type.chatBody.copy(textDirection = TextDirection.Content), color = colors?.ink ?: Palette.text)
    }
}

/** The message a reply quotes, as its first line without Markdown markers: in its bubble, and in the composer while replying. */
@Composable internal fun QuoteLine(text: String, modifier: Modifier = Modifier, color: Color = Palette.secondary, open: (() -> Unit)? = null) {
    val clickable = if (open != null) Modifier.clickable(role = Role.Button, onClick = open).semantics {
        contentDescription = "Opens the quoted message"
    } else Modifier
    Row(modifier.then(clickable).semantics(mergeDescendants = true) {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Symbol("text.bubble", size = 14.dp, tint = color)
        Text("\u201c${messagePreview(text)}\u201d", style = Type.subheadline, color = color, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable private fun SendStatusLine(status: String?, working: Boolean = false) {
    // sent/delivered/delivering are the states the host already sends; no new polling or wire field.
    if (status == "sent" || status == "delivered") {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(3.dp),
            modifier = Modifier.semantics { contentDescription = tr("Delivered") }) {
            Symbol("checkmark.circle.fill", size = 12.dp, tint = Palette.accent)
            Text(tr("Delivered"), style = Type.caption2, color = Palette.tertiary)
        }
        return
    }
    val text = when (status) {
        "sending" -> if (working) "Waiting for the bot to finish" else "Sending\u2026"
        "cancelled" -> "Not sent \u2014 stopped"
        "delivering" -> "Delivered to the computer"
        else -> null
    }
    if (text != null) Text(tr(text), style = Type.caption2, color = Palette.tertiary)
}

/** A message this phone is still delivering: the same bubble, with how far it got. */
@Composable internal fun PendingBubble(send: PendingSend, groupStart: Boolean, state: AppState, store: AppStore,
    heldBehindUnsent: Boolean = false) {
    val compact = LocalUiDensity.current == UiDensity.Compact
    val colors = yourBubbleColors(state.bots.firstOrNull { it.id == send.botId })
    Column(Modifier.fillMaxWidth().padding(top = if (groupStart) (if (compact) 8.dp else 12.dp) else (if (compact) 2.dp else 4.dp)).padding(start = 56.dp),
        horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        for (file in send.files) Text(file.name + " · " + formatBytes(file.size), Modifier.clip(RoundedRectangle(14.dp))
            .background(Palette.surface).padding(horizontal = 12.dp, vertical = 8.dp), style = Type.chatFootnote, color = Palette.text)
        if (send.text.isNotEmpty() || send.replyTo != null) Box(Modifier.clip(RoundedRectangle(18.dp))) { UserText(send.text, send.replyTo, colors) }
        when (send.status) {
            SendStatus.Sending -> Text(state.uploadProgress[send.nonce]?.let { "Uploading files · $it%" } ?: "Sending…",
                style = Type.caption2, color = Palette.tertiary)
            SendStatus.Delivering -> Text("Delivered to the computer", style = Type.caption2, color = Palette.tertiary)
            SendStatus.Waiting, SendStatus.Held -> Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(
                    if (heldBehindUnsent) "Waits for the message that was not sent" else "Waiting for the computer to come online",
                    style = Type.caption2,
                    color = Palette.tertiary,
                )
                Box(Modifier.clickable(role = Role.Button) { store.cancelQueued(send) }.semantics { contentDescription = "Don't send" }) {
                    Symbol("xmark.circle", size = 14.dp, tint = Palette.tertiary)
                }
            }
            SendStatus.Failed -> Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(send.error ?: "Failed to send", style = Type.caption2.bold, color = Palette.danger)
                Box(Modifier.clickable(role = Role.Button) { store.retry(send) }.semantics { contentDescription = "Resend" }) {
                    Symbol("arrow.clockwise", size = 14.dp, tint = Palette.text)
                }
                Box(Modifier.clickable(role = Role.Button) { store.discard(send) }.semantics { contentDescription = "Delete" }) {
                    Symbol("trash", size = 14.dp, tint = Palette.text)
                }
            }
        }
    }
}

@Composable private fun AgentBubble(entry: Entry, state: AppState, store: AppStore, openTrace: () -> Unit, reply: (() -> Unit)?, forward: (() -> Unit)?, thread: String?, openArtifact: (OpenArtifact) -> Unit, speeds: (() -> Unit)?, branch: (() -> Unit)?) {
    val context = LocalContext.current
    val files = entry.files
    val artifact = entry.artifact
    Column(Modifier.fillMaxWidth().padding(end = 40.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        ForwardedLabel(entry)
        // Artifact cards and downloaded files keep the original message's actions.
        if (artifact != null) ArtifactCardView(artifact, entry.botId, state, store,
            Modifier.contextActions(reactions = reactionPick(entry, store),
                onClick = { openArtifact(OpenArtifact(entry.botId, artifact.id, artifact.title, entry.id)) }) {
                messageMenu(context, entry, reply, openTrace, store, quote = { store.quoteMessage(entry, thread) }, forward = forward, speeds = speeds, branch = branch)
            })
        else if (files.isNotEmpty()) Column(Modifier.contextActions(reactions = reactionPick(entry, store)) {
            messageMenu(context, entry, reply, openTrace, store, quote = { store.quoteMessage(entry, thread) }, forward = forward, speeds = speeds, branch = branch)
        },
            verticalArrangement = Arrangement.spacedBy(4.dp)) {
            SharedFilesList(entry, files, state, store)
            // A file a media tool made keeps what was asked for under it.
            if (entry.madeMedia != null && entry.text.isNotEmpty()) AgentText(entry.text, selectable = false)
        } else if (entry.text.isNotEmpty()) Box(Modifier.clip(RoundedRectangle(18.dp)).background(Palette.bubbleAgent).swipeToReply(reply)
            .contextActions(reactions = reactionPick(entry, store), preview = { AgentText(entry.text, selectable = true) }) {
                messageMenu(context, entry, reply, openTrace, store, quote = { store.quoteMessage(entry, thread) }, forward = forward, speeds = speeds, branch = branch)
            }) { AgentText(entry.text, selectable = false) }
    }
}

/**
 * A reply. Holding it opens its menu over a lifted copy, as on iOS, so only that copy is `selectable`:
 * text selection takes the same long press.
 */
@Composable private fun AgentText(text: String, selectable: Boolean) {
    val compact = LocalUiDensity.current == UiDensity.Compact
    Box(Modifier.background(Palette.bubbleAgent).padding(horizontal = 16.dp, vertical = if (compact) 8.dp else 10.dp)) {
        MarkdownText(text, selectable)
    }
}

/** Under a message with a thread (Slack's): how many replied, how recently. */
@Composable private fun ThreadChip(entry: Entry, state: AppState, open: (() -> Unit)?) {
    val summary = entry.data["thread"] as? JsonObject ?: return
    val count = summary["count"]?.jsonPrimitive?.intOrNull ?: 0
    if (count == 0 || open == null) return
    val unread = summary["unread"]?.jsonPrimitive?.intOrNull ?: 0
    val lastAt = summary["lastAt"]?.jsonPrimitive?.longOrNull ?: 0
    val authors = (summary["authors"] as? JsonArray)?.mapNotNull { id -> state.bots.firstOrNull { it.id == id.jsonPrimitive.content } }.orEmpty()
    val (source, pressed) = rememberPress()
    Row(Modifier.pressScale(pressed).clip(Capsule()).background(Palette.surface)
        .clickable(source, null, role = Role.Button, onClick = open)
        .semantics { contentDescription = "View thread, $count ${if (count == 1) "reply" else "replies"}" + if (unread > 0) ", $unread new" else "" }
        .padding(horizontal = 10.dp, vertical = 5.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy((-6).dp)) {
            for (bot in authors.take(3)) CharacterAvatar(bot.avatarShape, bot.avatarColor, 18.dp)
        }
        Text(if (count == 1) "1 reply" else "$count replies", style = Type.chatFootnote.semibold, color = Palette.accent)
        if (unread > 0) Text("$unread new", style = Type.chatFootnote.semibold, color = Palette.text)
        else if (lastAt > 0) Text(RelativeTime.day(lastAt), style = Type.chatFootnote, color = Palette.tertiary)
        Symbol("chevron.right", size = 12.dp, tint = Palette.tertiary)
    }
}

/** The user's reactions under a message; tapping one takes it back. */
@Composable private fun ReactionsRow(entry: Entry, store: AppStore) {
    val reactions = entry.reactions
    if (reactions.isEmpty()) return
    val haptics = LocalCodyncHaptics.current
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        for (emoji in reactions) {
            val (source, pressed) = rememberPress()
            Text(emoji, Modifier.pressScale(pressed).clip(Capsule()).background(Palette.surface)
                .clickable(source, null, role = Role.Button) {
                    haptics.perform(CodyncHaptic.Reaction)
                    store.command("react", body("entryId" to entry.id, "emoji" to emoji), "react:" + entry.id)
                }
                .semantics { contentDescription = "Remove reaction $emoji" }
                .padding(horizontal = 8.dp, vertical = 3.dp), style = Type.system(15f))
        }
    }
}

/**
 * A routine's run in the main chat: tapping it opens Routines on that routine. A failed run that
 * still offers a retry can be tried again or ended there, keeping the messages.
 */
@Composable internal fun RoutineNotice(entry: Entry, state: AppState, store: AppStore, open: () -> Unit) {
    val busy = "retry:" + entry.id in state.busy || "cancel:" + entry.id in state.busy
    val failed = entry.data.text("source") == "scheduled_task" && entry.data["style"] != null
    val cancelled = entry.data["cancelled"]?.jsonPrimitive?.booleanOrNull == true
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(Modifier.plainButton(action = open).padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Symbol("clock.arrow.circlepath", size = 15.dp, tint = Palette.secondary)
            Text(entry.text.ifEmpty { "Routine" }, style = Type.chatFootnote, color = Palette.secondary)
            Text(tr(entry.text.ifEmpty { "Routine" }), style = Type.footnote, color = Palette.secondary)
        }
        if (entry.data["retry"]?.jsonPrimitive?.booleanOrNull == true) {
            if (busy) Spinner(12.dp)
            else IconButton(tr("Try again"), "arrow.clockwise", enabled = !busy) { store.retryRoutineRun(entry) }
        }
        if (failed && !cancelled) IconButton(tr("Cancel task"), "xmark", enabled = !busy) { store.cancelTask(entry) }
        if (cancelled) Text(tr("Cancelled"), style = Type.caption, color = Palette.tertiary)
    }
}

@Composable private fun NoticeRow(entry: Entry, state: AppState, store: AppStore) {
    val text = entry.text
    val seconds = entry.data["callSeconds"]?.jsonPrimitive?.longOrNull
    when {
        seconds != null && entry.data.text("source") == "voice_receipt" -> VoiceReceipt(entry, store, seconds, entry.data.text("voiceTranscriptText") ?: "No transcript was captured. Write only decisions you remember and personally confirm.")
        seconds != null -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
            Symbol("waveform", size = 15.dp, tint = Palette.secondary)
            Spacer(Modifier.width(6.dp))
            Text("$text · %02d:%02d".format(seconds / 60, seconds % 60), style = Type.chatFootnote.monospacedDigit, color = Palette.secondary)
        }
        entry.data.text("style") == "divider" -> Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(Modifier.weight(1f).height(1.dp).background(Palette.border))
            Text(text, Modifier.widthIn(max = 260.dp), style = Type.caption2, color = Palette.tertiary, textAlign = TextAlign.Center)
            Box(Modifier.weight(1f).height(1.dp).background(Palette.border))
        }
        entry.data.text("style") == "error" -> ErrorNotice(entry, state, store)
        "memoryUndo" in entry.data -> LearnedNotice(entry, store)
        // A fresh conversation starts at the left, as on the iPhone.
        "handoff" in entry.data -> Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Symbol("arrow.triangle.branch", size = 13.dp, tint = Palette.secondary)
            Text(text, style = Type.chatFootnote, color = Palette.secondary)
        }
        "agentSwitch" in entry.data -> AgentSwitchLine(text, (entry.data["agentSwitch"] as? JsonObject)?.text("carried"))
        else -> Text(text, Modifier.fillMaxWidth(), style = Type.chatFootnote, color = Palette.secondary, textAlign = TextAlign.Center)
    }
}

/** Another agent took over the chat (or its own is back): tapping the line unfolds what the new agent was told. */
@Composable private fun AgentSwitchLine(text: String, carried: String?) {
    val label: @Composable RowScope.() -> Unit = {
        Symbol("arrow.turn.down.right", size = 13.dp, tint = Palette.secondary)
        Spacer(Modifier.width(6.dp))
        Text(text, Modifier.weight(1f, fill = false), style = Type.footnote, color = Palette.secondary)
    }
    var expanded by remember { mutableStateOf(false) }
    if (carried.isNullOrEmpty()) Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, content = label)
    else Disclosure(expanded, { expanded = !expanded }, Modifier.fillMaxWidth(), label) {
        SelectionContainer {
            Text(carried, Modifier.fillMaxWidth().clip(RoundedRectangle(12.dp)).background(Palette.bubbleAgent).padding(12.dp),
                style = Type.footnote, color = Palette.secondary)
        }
    }
}

/** The latest thinking of the turn running in a chat (`thread` null) or thread. */
internal fun currentThinking(entries: List<Entry>, botId: String, thread: String?): String? {
    for (e in entries.asReversed()) {
        if (e.botId != botId || e.threadId != thread) continue
        if (e.kind == "user" || (e.kind == "agent" && e.data["final"]?.jsonPrimitive?.booleanOrNull == true)) return null
        if (e.kind == "thought" && e.text.isNotEmpty()) return e.text
    }
    return null
}

/** The start of an empty chat: who the bot is and how it works. */
@Composable internal fun IntroCard(bot: Bot, state: AppState) {
    val members = bot.members.mapNotNull { id -> state.bots.firstOrNull { it.id == id } }
    Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp).padding(top = 40.dp), horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp)) {
        BotAvatar(bot, state.bots, 72.dp)
        Text(bot.name, style = Type.title2.semibold, color = Palette.text)
        val lines = if (bot.kind == "group") listOfNotNull(
            members.joinToString(" · ") { it.name }.takeIf { bot.name != members.joinToString(", ") { it.name } },
            bot.description.ifEmpty { null }) else listOfNotNull(
            if (bot.managedWorkspace) "${backendName(state, bot.backend)} · Personal workspace" else "${backendName(state, bot.backend)} in ${bot.cwd}",
            if (bot.managedWorkspace) "${backendName(state, bot.backend)} · ${tr("Personal workspace")}"
            else fill(tr("{agent} in {path}"), "agent" to backendName(state, bot.backend), "path" to bot.cwd),
            bot.description.ifEmpty { null })
        for (line in lines) Text(line, style = Type.chatSubheadline, color = Palette.secondary, textAlign = TextAlign.Center)
        Text(if (bot.kind == "group") "Everyone answers in turn. @mention a bot to ask just that one."
            else "Tell it what you need. You'll get a notification when it's done or needs you.",
            Modifier.padding(top = 4.dp), style = Type.chatSubheadline, color = Palette.secondary, textAlign = TextAlign.Center)
    }
}

/** A routine's thread root: opens it, with a dot while it has unread replies. */
@Composable private fun RoutineThreadChip(entry: Entry, store: AppStore) {
    if (entry.threadId != null || entry.data["routineThread"] == null) return
    val unread = entry.threadUnread ?: 0
    val pressed = rememberPress().second
    Row(Modifier.pressScale(pressed).clip(Capsule()).background(Palette.surface)
        .clickable(role = Role.Button) { store.openBot(entry.botId, entry.id) }
        .padding(horizontal = 10.dp, vertical = 5.dp), verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        if (unread > 0) Box(Modifier.size(7.dp).clip(RoundedRectangle(4.dp)).background(Palette.accent))
        Text(if (unread > 0) "$unread ${tr("in the thread")}" else tr("Open the thread"),
            style = Type.chatFootnote.semibold, color = Palette.accent)
        Symbol("chevron.right", size = 12.dp, tint = Palette.tertiary)
    }
}


