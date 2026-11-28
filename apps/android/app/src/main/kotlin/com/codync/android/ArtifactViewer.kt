package com.codync.android

import android.graphics.Bitmap
import android.graphics.Canvas
import android.util.Base64
import android.view.View
import android.webkit.WebView
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Artifact
import com.codync.android.core.Bot
import com.codync.android.core.LinkState
import com.codync.android.core.artifactDraftKey
import com.codync.android.core.artifactQuote
import com.codync.android.design.*
import com.kyant.shapes.Capsule
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * The artifact a viewer shows, with what's known before its details arrive: a title, and the card to reply to. `botId`: the
 * bot that owns it, not always the chat's (a group member's Library, from the group).
 */
data class OpenArtifact(val botId: String, val id: String, val title: String, val entryId: String?)

/**
 * `content` over everything while `open` is set, sliding up like a full-screen cover; it keeps its artifact while it slides
 * away. The caller's `content` brings the state, so the layer follows it as a sheet's content does.
 */
@Composable internal fun ArtifactLayer(open: OpenArtifact?, content: @Composable (OpenArtifact) -> Unit) {
    val visible = remember { MutableTransitionState(false) }
    visible.targetState = open != null
    var last by remember { mutableStateOf(open) }
    if (open != null) last = open
    if (!visible.currentState && !visible.targetState) return
    Overlay {
        AnimatedVisibility(visible, enter = slideInVertically(Motion.layoutOffset) { it } + fadeIn(Motion.fade()),
            exit = slideOutVertically(Motion.layoutOffset) { it } + fadeOut(Motion.fade())) {
            last?.let { content(it) }
        }
    }
}

/**
 * An artifact full size (docs/features/artifacts.md): close, its title (tap to rename) and share on top, a message about it
 * at the bottom. It reads the artifact again when the bot publishes a newer version.
 */
@Composable internal fun ArtifactViewer(open: OpenArtifact, bot: Bot, state: AppState, store: AppStore, close: () -> Unit, openArtifact: (OpenArtifact) -> Unit = {}) {
    val scope = rememberCoroutineScope()
    val artifacts = state.artifacts
    val artifact = artifacts.details[open.id]
    val title = artifact?.title ?: open.title
    val newest = artifacts.newest(open.id)
    val online = state.actualConnection is LinkState.Ready
    var tweaks by remember(open.id) { mutableStateOf<List<ArtifactTweak>>(emptyList()) }
    var viewerError by remember(open.id) { mutableStateOf<String?>(null) }
    LaunchedEffect(open.id, newest, online) { store.loadArtifact(bot.id, open.id) }
    LaunchedEffect(open.id, newest) {
        tweaks = emptyList()
        viewerError = null
    }
    var renaming by remember { mutableStateOf(false) }
    var versions by remember(open.id) { mutableStateOf<Artifact?>(null) }
    var publicLink by remember(open.id) { mutableStateOf(false) }
    var watermarking by remember(open.id) { mutableStateOf(false) }
    var comments by remember(open.id) { mutableStateOf(false) }
    var deleting by remember(open.id) { mutableStateOf(false) }
    var presenting by remember(open.id) { mutableStateOf(false) }
    var webView by remember(open.id) { mutableStateOf<WebView?>(null) }
    var inkBackground by remember(open.id) { mutableStateOf<Bitmap?>(null) }
    var inking by remember(open.id) { mutableStateOf(false) }
    // A deck's slide (its manifest drives navigation; the HTML keeps its own #slide-<n> anchors).
    var slide by remember(open.id) { mutableStateOf(0) }
    val slides = artifact?.deckSlides.orEmpty()
    val index = slide.coerceIn(0, (slides.size - 1).coerceAtLeast(0))
    val device = ArtifactDeviceChoice.current
    // A message about the artifact replies to its card; an artifact without one (a routine run) has nothing to answer.
    val quote = (artifact?.entryId ?: open.entryId)?.let {
        artifactQuote(it, artifact?.botId ?: open.botId, open.id, title)
    }
    AnalyticsOnAppear(AnalyticsEvent.ScreenViewed(AnalyticsScreen.Artifact))
    // The artifact crashed its renderer: this view is done; opening the artifact again starts a new one.
    var gone by remember(open.id) { mutableStateOf(false) }
    BackHandler { if (presenting) presenting = false else close() }
    Column(Modifier.fillMaxSize().background(if (presenting) Color.Black else Palette.background).statusBarsPadding().navigationBarsPadding().imePadding()) {
        if (!presenting) ScreenHeader({ IconButton("Close artifact", "xmark", action = close) }, {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp),
                modifier = Modifier.padding(horizontal = 56.dp).plainButton { renaming = true }) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(1.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(title, style = Type.body.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (artifact?.pinned == true) Symbol("pin.fill", size = 12.dp, tint = Palette.secondary)
                    }
                    artifact?.provenance?.line?.let { Text(it, style = Type.caption2, color = Palette.tertiary, maxLines = 1, overflow = TextOverflow.Ellipsis) }
                    artifact?.signature?.let {
                        Text("Signed by this computer · ${it.algorithm}", style = Type.caption2, color = Palette.tertiary,
                            maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
            }
        }, trailing = {
            DropdownMenu({ ArtifactDevice.values().map { choice ->
                MenuItem(choice.label, selected = choice == device) { ArtifactDeviceChoice.current = choice }
            } }, Modifier.size(44.dp).glass(Capsule()), label = "View in") {
                Symbol("iphone", size = 21.dp, tint = Palette.text)
            }
            IconButton("Share artifact", "square.and.arrow.up") { store.shareArtifact(bot.id, open.id, title) }
            if (artifact != null) {
                DropdownMenu({ buildList {
                    add(MenuItem("Implement this design", icon = "wrench.and.screwdriver") { implement(artifact.botId, artifact, store, close) })
                    add(MenuItem("Comments", icon = "text.bubble") { comments = true })
                    add(MenuItem("Annotate", icon = "pencil.tip") {
                        inkBackground = webView?.let(::captureArtifact)
                        inking = true
                    })
                    add(MenuItem("Save as HTML", icon = "square.and.arrow.down") {
                        store.exportArtifactHtml(artifact.botId, open.id, title)
                    })
                    add(MenuItem("Save as PDF", icon = "doc.richtext") {
                        store.exportArtifactFile(artifact.botId, open.id, title, "pdf")
                    })
                    add(MenuItem("Save as PNG", icon = "photo") {
                        store.exportArtifactFile(artifact.botId, open.id, title, "png")
                    })
                    add(MenuItem("Public link…", icon = "globe") { publicLink = true })
                    add(MenuItem(if (artifact.watermark == null) "Watermark…" else "Change watermark…", icon = "note.text") {
                        watermarking = true
                    })
                    add(MenuItem("Present", icon = "play.rectangle") { presenting = true })
                    add(MenuItem("Reduce motion", icon = "cursorarrow.motionlines", selected = artifacts.reducedMotion) {
                        store.setReducedMotion(!artifacts.reducedMotion)
                    })
                    add(MenuItem("Sign artifact", icon = "checkmark.seal") {
                        scope.launch {
                            try { store.signArtifact(artifact.botId, open.id) } catch (error: Exception) { store.showError(error) }
                        }
                    })
                    if (artifact.signature != null) {
                        add(MenuItem("Check signature", icon = "checkmark.shield") {
                            scope.launch {
                                try {
                                    val answer = store.verifyArtifact(artifact.botId, open.id)
                                    if (!answer.valid) store.showError(IllegalStateException(answer.reason))
                                } catch (error: Exception) {
                                    store.showError(error)
                                }
                            }
                        })
                    }
                    add(MenuItem(if (artifact.pinned) "Unpin" else "Pin", icon = "pin") {
                        store.pinArtifact(bot.id, open.id, !artifact.pinned)
                    })
                    add(MenuItem("Versions", icon = "clock.arrow.circlepath") { versions = artifact })
                    add(MenuItem("Delete artifact", icon = "trash", destructive = true) {
                        deleting = true
                    })
                } }, Modifier.size(44.dp).glass(Capsule()), label = "$title actions") {
                    Symbol("ellipsis", size = 21.dp, tint = Palette.text)
                }
            }
        })
        if (!presenting && slides.isNotEmpty()) ArtifactDeckRail(slides, index, approved = { artifact?.isSlideApproved(it) == true }) { slide = it }
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            val html = artifacts.html[open.id]?.text
            val failure = artifacts.failures[open.id]
            when {
                gone -> ArtifactFailure(null)
                // A newer version that couldn't be read leaves the one shown.
                html != null -> ArtifactDeviceFrame(if (presenting) ArtifactDevice.None else device) {
                    ArtifactWebView(
                        open.id, html, interactive = true, gone = { gone = true }, modifier = Modifier.fillMaxSize(),
                        slide = if (slides.isEmpty()) null else index + 1,
                        swipe = if (slides.isEmpty()) null else { step -> slide = (index + step).coerceIn(0, slides.lastIndex) },
                        tweaks = tweaks,
                        reducedMotion = artifacts.reducedMotion,
                        watermark = artifact?.watermark,
                        onTweaks = { tweaks = it },
                        onFetch = { url, method, body ->
                            store.artifactFetch(artifact?.botId ?: open.botId, url, method, body)
                        },
                        onForm = { values ->
                            val card = quote
                            if (card == null) {
                                viewerError = "This artifact has no card to answer"
                            } else {
                                viewerError = null
                                store.sendArtifactForm(artifact?.botId ?: open.botId, card, values)
                            }
                        },
                        onError = { viewerError = it },
                        onOpenArtifact = { id ->
                            scope.launch {
                                runCatching { store.resolveArtifact(id) }.getOrNull()?.let { found ->
                                    openArtifact(OpenArtifact(found.botId, found.id, found.title, found.entryId))
                                }
                            }
                        },
                        onView = { webView = it },
                    )
                }
                failure != null -> ArtifactFailure(failure)
                else -> Spinner(20.dp)
            }
            if (inking) {
                Box(Modifier.fillMaxSize().background(Palette.background)) {
                    ArtifactInkOverlay(inkBackground,
                        onCancel = { inking = false; inkBackground = null },
                        onSubmit = { note, png ->
                            inking = false
                            inkBackground = null
                            val shot = Base64.encodeToString(png, Base64.NO_WRAP)
                            scope.launch {
                                try { store.addArtifactComment(bot.id, open.id, "body", note.ifEmpty { "Annotated screenshot" }, shot) }
                                catch (error: Exception) { store.showError(error) }
                            }
                        })
                }
            }
            if (tweaks.isNotEmpty() && !presenting) {
                ArtifactTweaksPanel(tweaks, { tweak, value ->
                    tweaks = tweaks.map { if (it.id == tweak.id) it.copy(value = value) else it }
                }, Modifier.align(Alignment.BottomEnd).padding(16.dp))
            }
            if (presenting) {
                Row(Modifier.align(Alignment.TopEnd).padding(12.dp), verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (slides.isNotEmpty()) {
                        IconButton("Previous slide", "chevron.left") { slide = (index - 1).coerceAtLeast(0) }
                        Text("${index + 1} / ${slides.size}", style = Type.caption, color = Color.White)
                        IconButton("Next slide", "chevron.right") { slide = (index + 1).coerceAtMost(slides.lastIndex) }
                    }
                    IconButton("Exit presentation", "xmark") { presenting = false }
                }
            }
        }
        if (!presenting && slides.isNotEmpty()) {
            ArtifactDeckNotes(slides.getOrNull(index))
            ArtifactDeckApproval(
                approved = artifact?.isSlideApproved(index) == true,
                busy = "slide-approval:${open.id}:$index" in state.busy,
            ) { store.setSlideApproval(bot.id, open.id, index) }
        }
        if (presenting && slides.isNotEmpty()) ArtifactDeckNotes(slides.getOrNull(index))
        viewerError?.let { Text(it, style = Type.caption, color = Palette.danger, modifier = Modifier.padding(horizontal = 16.dp)) }
        // No card (a routine run published it): nothing a message could reply to.
        if (!presenting && quote != null) MessageComposer(bot, state, store, onCall = null, replyTo = quote, about = title, draftKey = artifactDraftKey(bot.id, open.id))
    }
    RenameArtifactDialog(title.takeIf { renaming }, { renaming = false }) { store.renameArtifact(bot.id, open.id, it) }
    WatermarkArtifactDialog(artifact.takeIf { watermarking }, { watermarking = false }) { text ->
        store.watermarkArtifact(bot.id, open.id, text)
    }
    ArtifactVersionsSheet(versions, bot.id, store) { versions = null }
    ArtifactPublicLinkSheet(artifact.takeIf { publicLink }, bot.id, store) { publicLink = false }
    ArtifactCommentsSheet(artifact.takeIf { comments }, bot.id, store) { comments = false }
    CodyncDialog("Delete artifact?", deleting, { deleting = false },
        "Its cards stay in the chat. Its versions go too, and this can't be undone.") {
        listOf(DialogAction("Delete artifact", destructive = true) {
            store.deleteArtifact(bot.id, open.id)
            close()
        })
    }
}

/** What the artifact shows now, drawn into a bitmap for the ink overlay's background. */
private fun captureArtifact(view: View): Bitmap? = runCatching {
    if (view.width <= 0 || view.height <= 0) return null
    Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
}.getOrNull()

/**
 * "Implement this design": sends the artifact to its bot as the spec for the code it should become, in the bot's own
 * chat, and closes the viewer. The bot's own tools make the branch, run the checks and open the PR.
 */
private fun implement(botId: String, artifact: Artifact, store: AppStore, close: () -> Unit) {
    store.sendToBot(botId, artifact.implementationPrompt)
    close()
}

@Composable private fun ArtifactFailure(detail: String?) {
    Column(Modifier.padding(32.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(tr("Couldn't open the artifact"), style = Type.headline, color = Palette.text, textAlign = TextAlign.Center)
        if (detail != null) Text(detail, style = Type.subheadline, color = Palette.secondary, textAlign = TextAlign.Center)
    }
}

/** "Watermark": the artifact's corner label, saved on Save; an empty field removes it. */
@Composable internal fun WatermarkArtifactDialog(artifact: Artifact?, dismiss: () -> Unit, save: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    // Set when it opens; kept while it fades away. Each opening starts from the label the artifact has now.
    LaunchedEffect(artifact != null) { if (artifact != null) text = artifact.watermark.orEmpty() }
    CodyncDialog("Watermark", artifact != null, dismiss,
        message = "A short label the viewer and exported PDF or PNG keep in a corner. Leave it empty to remove it.",
        field = {
            val focus = remember { FocusRequester() }
            LaunchedEffect(Unit) { focus.requestFocus() }
            PlainTextField(text, { text = it }, Modifier.fillMaxWidth().focusRequester(focus).pill(Palette.background), "Draft", singleLine = true)
        }) { listOf(DialogAction("Save") { save(text) }) }
}

/** "Rename artifact" for the artifact titled `current`, shown while it's set. */
@Composable internal fun RenameArtifactDialog(current: String?, dismiss: () -> Unit, rename: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    // Set when it opens; kept while it fades away.
    LaunchedEffect(current) { if (current != null) text = current }
    CodyncDialog("Rename artifact", current != null, dismiss, field = {
        val focus = remember { FocusRequester() }
        LaunchedEffect(Unit) { focus.requestFocus() }
        PlainTextField(text, { text = it }, Modifier.fillMaxWidth().focusRequester(focus).pill(Palette.background), "Artifact title", singleLine = true)
    }) { listOf(DialogAction("Save") { text.trim().takeIf { it.isNotEmpty() && it != current }?.let(rename) }) }
}
