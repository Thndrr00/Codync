package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Attachment
import com.codync.android.core.Bot
import com.codync.android.core.Artifact
import com.codync.android.core.ArtifactCollection
import com.codync.android.core.ArtifactSearchItem
import com.codync.android.core.LibraryItem
import com.codync.android.core.LibraryPeriod
import com.codync.android.core.LinkState
import com.codync.android.design.*
import com.kyant.shapes.RoundedRectangle
import kotlinx.coroutines.delay

/**
 * A chat's Library, on its bot's details (docs/features/artifacts.md): the artifacts its bot published and the files shared
 * in it, newest first by day. Each opens as it does in the chat.
 */
@Composable internal fun LibraryView(bot: Bot, state: AppState, store: AppStore, open: (OpenArtifact) -> Unit) {
    val online = state.actualConnection is LinkState.Ready
    AnalyticsOnAppear(AnalyticsEvent.ScreenViewed(AnalyticsScreen.Library))
    var reload by remember { mutableStateOf(0) }
    LaunchedEffect(bot.id, online, reload) { if (online) store.loadLibrary(bot.id) }
    val all = state.artifacts.chatLibrary(bot, state.library[bot.id].orEmpty())
    var renaming by remember { mutableStateOf<Artifact?>(null) }
    var image by remember { mutableStateOf<Attachment?>(null) }
    var versions by remember { mutableStateOf<Artifact?>(null) }
    var deleting by remember { mutableStateOf<Artifact?>(null) }
    var collecting by remember { mutableStateOf<Artifact?>(null) }
    var collections by remember(bot.id) { mutableStateOf<List<ArtifactCollection>>(emptyList()) }
    var collection by remember(bot.id) { mutableStateOf<String?>(null) }
    var query by remember(bot.id) { mutableStateOf("") }
    var results by remember(bot.id) { mutableStateOf<List<ArtifactSearchItem>?>(null) }
    LaunchedEffect(bot.id, online, reload) {
        if (online) collections = runCatching { store.artifactCollections(bot.id) }.getOrDefault(emptyList())
    }
    LaunchedEffect(bot.id, query) {
        val text = query.trim()
        if (text.isEmpty()) {
            results = null
            return@LaunchedEffect
        }
        delay(220)
        results = runCatching { store.searchArtifacts(bot.id, text) }.getOrDefault(emptyList())
    }
    val found = results.orEmpty().associateBy { it.artifactId }
    val active = collections.firstOrNull { it.name == collection }
    val searching = query.isNotBlank()
    val items = all.filter { item ->
        if (searching) return@filter item is LibraryItem.ArtifactItem && found.containsKey(item.artifact.id)
        if (active != null) return@filter item is LibraryItem.ArtifactItem && item.artifact.id in active.artifactIds
        true
    }
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SearchField(query, { query = it }, prompt = "Search artifacts")
        if (!searching && collections.isNotEmpty()) Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            SectionHeading("Collections", Modifier.padding(start = 2.dp))
            Column(Modifier.fillMaxWidth().cardGroup()) {
                for ((index, entry) in collections.withIndex()) {
                    if (index > 0) Hairline(Modifier.padding(horizontal = 16.dp))
                    LibraryRow(Modifier.plainButton { collection = if (entry.name == collection) null else entry.name },
                        { Symbol(if (entry.name == collection) "rectangle.stack.fill" else "rectangle.stack", size = 22.dp, tint = Palette.secondary) }) {
                        NameAndDetail(entry.name, "${entry.artifactIds.size} ${tr("artifacts")}")
                    }
                }
            }
        }
        when {
            items.isNotEmpty() -> Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
                for ((period, members) in LibraryPeriod.sections(items)) Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    SectionHeading(period.title, Modifier.padding(start = 2.dp))
                    Column(Modifier.fillMaxWidth().cardGroup()) {
                        for ((index, item) in members.withIndex()) {
                            if (index > 0) Hairline(Modifier.padding(horizontal = 16.dp))
                            when (item) {
                                is LibraryItem.ArtifactItem -> ArtifactRow(item.artifact, found[item.artifact.id]?.snippet, {
                                    open(OpenArtifact(bot.id, item.artifact.id, item.artifact.title, item.artifact.entryId))
                                }, menu = {
                                    val artifact = item.artifact
                                    listOf(
                                        MenuItem("Open", icon = "arrow.up.right") {
                                            open(OpenArtifact(bot.id, artifact.id, artifact.title, artifact.entryId))
                                        },
                                        MenuItem("Rename artifact", icon = "pencil") { renaming = artifact },
                                        MenuItem("Add to collection", icon = "rectangle.stack.badge.plus") { collecting = artifact },
                                        MenuItem("Share artifact", icon = "square.and.arrow.up") { store.shareArtifact(bot.id, artifact.id, artifact.title) },
                                        MenuItem(if (artifact.pinned) "Unpin" else "Pin", icon = "pin", divider = true) {
                                            store.pinArtifact(bot.id, artifact.id, !artifact.pinned)
                                        },
                                        MenuItem("Versions", icon = "clock.arrow.circlepath") { versions = artifact },
                                        MenuItem("Delete artifact", icon = "trash", destructive = true) { deleting = artifact },
                                    )
                                })
                                is LibraryItem.FileItem -> FileRow(item, bot.id, state, store)
                                is LibraryItem.AttachmentItem -> AttachmentRow(item.file, bot.id, state, store) { image = item.file }
                            }
                        }
                    }
                }
            }
            "library:${bot.id}" in state.busy -> Box(Modifier.fillMaxWidth().padding(top = 40.dp), contentAlignment = Alignment.Center) { Spinner(20.dp) }
            else -> EmptyLibrary(bot.name)
        }
    }
    // The artifact as composed: Save closes the dialog (clearing `renaming`) before it renames.
    val target = renaming
    RenameArtifactDialog(target?.title, { renaming = null }) { title -> target?.let { store.renameArtifact(bot.id, it.id, title) } }
    AttachmentImageSheet(image, bot.id, state, store) { image = null }
    ArtifactVersionsSheet(versions, bot.id, store) { versions = null }
    ArtifactCollectionSheet(collecting, collections, bot.id, store) { collecting = null; reload++ }
    // The artifact as composed: Delete closes the dialog before the Library is read again.
    val doomed = deleting
    CodyncDialog("Delete artifact?", doomed != null, { deleting = null },
        "Its cards stay in the chat. Its versions go too, and this can't be undone.") {
        listOf(DialogAction("Delete artifact", destructive = true) { doomed?.let { store.deleteArtifact(bot.id, it.id) } })
    }
}

/** One row of the Library: what it is on the left, its name and detail. */
@Composable private fun LibraryRow(modifier: Modifier, leading: @Composable () -> Unit, content: @Composable RowScope.() -> Unit) {
    Row(modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Box(Modifier.size(36.dp), contentAlignment = Alignment.Center) { leading() }
        content()
    }
}

/** An artifact: tapping opens it, holding opens its menu; a pin marks one kept at the top of the Library. */
@Composable private fun ArtifactRow(artifact: Artifact, snippet: String? = null, open: () -> Unit, menu: () -> List<MenuItem>) {
    LibraryRow(Modifier.contextActions(onClick = open) { menu() }, { Symbol("chart.bar.doc.horizontal", size = 22.dp, tint = Palette.secondary) }) {
        if (artifact.pinned) Symbol("pin.fill", size = 12.dp, tint = Palette.secondary)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(artifact.title, style = Type.system(13f), color = Palette.text, maxLines = 2, overflow = TextOverflow.Ellipsis)
            val detail = snippet?.let { "…$it…" } ?: artifact.provenance?.line
            if (detail != null) Text(detail, style = Type.caption2, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

/** A file the bot shared: tapping downloads it to the share sheet, as its card in the chat does (again: cancels). */
@Composable private fun FileRow(item: LibraryItem.FileItem, botId: String, state: AppState, store: AppStore) {
    val download = state.fileDownloads[item.file.id]
    val busy = download is FileDownloadState.Downloading
    LibraryRow(Modifier.plainButton { if (busy) store.cancelFile(item.file.id) else store.saveFile(item.entryId, botId, item.file) },
        { Symbol(AttachmentIcon.symbol(item.file.name), size = 22.dp, tint = Palette.secondary) }) {
        NameAndDetail(item.file.name, detail(item.file, download))
    }
}

/** A file the user attached: an image opens full size, as in the chat; another file only shows. */
@Composable private fun AttachmentRow(file: Attachment, botId: String, state: AppState, store: AppStore, openImage: () -> Unit) {
    if (file.isImage) LibraryRow(Modifier.plainButton(action = openImage), {
        AttachmentImage(file, botId, 144, state, store, Modifier.size(36.dp).clip(RoundedRectangle(8.dp)), ContentScale.Crop)
    }) { NameAndDetail(file.name, formatBytes(file.size)) }
    else LibraryRow(Modifier.semantics(mergeDescendants = true) {}, { Symbol(AttachmentIcon.symbol(file.name), size = 22.dp, tint = Palette.secondary) }) {
        NameAndDetail(file.name, formatBytes(file.size))
    }
}

@Composable private fun RowScope.NameAndDetail(name: String, detail: String) {
    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(name, style = Type.system(13f), color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
        Text(detail, style = Type.caption2, color = Palette.secondary)
    }
}

@Composable private fun EmptyLibrary(name: String) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 32.dp, vertical = 48.dp), horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Symbol("books.vertical", size = 36.dp, tint = Palette.tertiary)
        Text(tr("Library is empty"), style = Type.headline, color = Palette.text, textAlign = TextAlign.Center)
        Text(tr("Artifacts {name} makes and files shared in this chat show here.").replace("{name}", name), style = Type.subheadline,
            color = Palette.secondary, textAlign = TextAlign.Center)
    }
}
