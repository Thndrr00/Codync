package com.codync.android

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Artifact
import com.codync.android.core.ArtifactPublicLink
import com.codync.android.core.ArtifactPublicLinkState
import com.codync.android.design.*
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * An artifact's public links ("Anyone with the link"): create one, copy its HTTPS URL, or revoke it. The host uploads
 * the version shown now as a snapshot, so a later publish leaves the link unchanged.
 */
@Composable internal fun ArtifactPublicLinkSheet(artifact: Artifact?, botId: String, store: AppStore, dismiss: () -> Unit) {
    CodyncSheet(item = artifact, onDismiss = dismiss) { target -> PublicLinkBody(target, botId, store) }
}

@Composable private fun PublicLinkBody(artifact: Artifact, botId: String, store: AppStore) {
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    var links by remember(artifact.id) { mutableStateOf<List<ArtifactPublicLink>?>(null) }
    var error by remember(artifact.id) { mutableStateOf<String?>(null) }
    var days by remember(artifact.id) { mutableIntStateOf(7) }
    var creating by remember(artifact.id) { mutableStateOf(false) }
    var copied by remember(artifact.id) { mutableStateOf<String?>(null) }
    var revoking by remember(artifact.id) { mutableStateOf<ArtifactPublicLink?>(null) }
    // A create or revoke went through: the list is read again.
    var reload by remember(artifact.id) { mutableStateOf(0) }
    LaunchedEffect(artifact.id, reload) {
        error = null
        try {
            links = store.artifactPublicLinks(botId, artifact.id)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't load the public links."
        }
    }

    fun copy(link: ArtifactPublicLink) {
        val url = link.url ?: return
        context.getSystemService(ClipboardManager::class.java)?.setPrimaryClip(ClipData.newPlainText("Public link", url))
        copied = link.id
    }

    fun create() {
        if (creating) return
        creating = true
        error = null
        copied = null
        scope.launch {
            try {
                val link = store.publishArtifactLink(botId, artifact.id, days)
                context.getSystemService(ClipboardManager::class.java)?.setPrimaryClip(ClipData.newPlainText("Public link", link.url))
                copied = link.id
                reload += 1
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't create the public link."
            } finally {
                creating = false
            }
        }
    }

    fun revoke(link: ArtifactPublicLink) {
        error = null
        scope.launch {
            try {
                store.revokeArtifactLink(botId, artifact.id, link.id)
                if (copied == link.id) copied = null
                reload += 1
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't revoke the public link."
            }
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Public link") { if (creating) Spinner(16.dp) }
        CardForm(Modifier.weight(1f)) {
            CardSection("Anyone with the link",
                "Anyone with the link can open this version of the artifact. It is served from Codync's cloud, so it opens " +
                    "even when this computer is offline, until it expires or you revoke it.") {
                row {
                    SegmentedChoice(days, listOf(7 to tr("7 days"), 30 to tr("30 days"), 90 to tr("90 days")), { days = it })
                }
                row {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        PrimaryButton(if (creating) tr("Creating…") else tr("Create public link"), Modifier.weight(1f),
                            enabled = !creating) { create() }
                        if (copied != null) Text(tr("Copied"), style = Type.caption2, color = Palette.tertiary)
                    }
                }
            }
            CardSection("Links") {
                val list = links
                when {
                    list == null && error == null -> row { Waiting("Loading links…") }
                    list != null && list.isEmpty() -> row {
                        Text(tr("No public links yet."), style = Type.body, color = Palette.secondary)
                    }
                    list != null -> for (link in list) row {
                        LinkRow(link, copied, copy = { copy(link) }, revoke = { revoking = link })
                    }
                }
                error?.let { message -> row { ErrorRow(message) } }
            }
            if (error != null && links == null) {
                SecondaryButton(tr("Refresh"), Modifier.fillMaxWidth()) { reload += 1 }
            }
        }
    }
    val target = revoking
    CodyncDialog("Revoke public link?", target != null, { revoking = null },
        "Anyone with this link will no longer be able to open the artifact. A new link can be made later.") {
        listOf(DialogAction("Revoke link", destructive = true) { target?.let { revoke(it) } })
    }
}

/** One link: its URL while it works, when it expires, and Copy or Revoke. */
@Composable private fun LinkRow(link: ArtifactPublicLink, copied: String?, copy: () -> Unit, revoke: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            val url = if (link.state == ArtifactPublicLinkState.Active) link.url else null
            Text(url ?: tr("This link no longer works"), style = Type.body, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
            Text(stateLine(link), style = Type.caption2, color = Palette.tertiary)
        }
        if (link.state == ArtifactPublicLinkState.Active && link.url != null) {
            SecondaryButton(if (copied == link.id) tr("Copied") else tr("Copy")) { copy() }
        }
        if (link.state != ArtifactPublicLinkState.Revoked) {
            SecondaryButton(tr("Revoke")) { revoke() }
        }
    }
}

@Composable private fun stateLine(link: ArtifactPublicLink): String {
    val whenText = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT).format(Date(link.expiresAt))
    val state = tr(link.state.label)
    return when (link.state) {
        ArtifactPublicLinkState.Active -> "$state · ${tr("Expires")} $whenText"
        ArtifactPublicLinkState.Expired -> "$state $whenText"
        ArtifactPublicLinkState.Revoked -> state
    }
}
