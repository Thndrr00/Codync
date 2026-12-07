package com.codync.android

import java.io.File
import java.util.UUID
import com.codync.android.core.*
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*
import kotlinx.serialization.json.*

// Artifacts bots publish (docs/features/artifacts.md): a chat's Library, each shown artifact's HTML (read again once a newer
// version is known), renaming and sharing.

private fun AppStore.updateArtifacts(change: (ArtifactCache) -> ArtifactCache) = mutableState.update { it.copy(artifacts = change(it.artifacts)) }

/** The `artifact` events in a batch: details only, a card or viewer showing the artifact reads its new HTML. */
internal fun AppStore.receiveArtifacts(events: List<MirrorEvent>) {
    val artifacts = events.filterIsInstance<MirrorEvent.ArtifactChanged>().map { it.artifact }
    if (artifacts.isNotEmpty()) updateArtifacts { cache -> artifacts.fold(cache, ArtifactCache::upsert) }
}

/**
 * A chat's Library, fetched when it shows: its artifacts' details join the artifact cache (events keep them current while
 * connected), its files stay listed for that chat. A group has no artifacts of its own: the rows the host lists are its
 * members' cards published there, so they are kept, each showing the newest title and pin the cache knows.
 */
internal fun ArtifactCache.chatLibrary(bot: Bot, listed: List<LibraryItem>): List<LibraryItem> {
    if (bot.kind != "group") return library(bot.id, listed)
    return listed.map { item ->
        if (item is LibraryItem.ArtifactItem) {
            val newest = details[item.artifact.id] ?: item.artifact
            LibraryItem.ArtifactItem(newest.updatedAt, newest)
        } else {
            item
        }
    }.sortedByDescending { it.at }
}

fun AppStore.loadLibrary(botId: String) = action("library:$botId") { readLibrary(botId) }

/** The chat took the artifact a widget link asked to open. */
fun AppStore.clearOpenArtifact() = mutableState.update { it.copy(openArtifact = null) }

/** The bot that owns artifact `id`: a group's card belongs to the member that published it, not to the room. */
private fun AppStore.artifactOwner(id: String, botId: String): String = state.value.artifacts.details[id]?.botId ?: botId

/** Reads `botId`'s Library from the computer: its files stay listed for that chat, its artifacts join the cache. */
private suspend fun AppStore.readLibrary(botId: String) {
    val response = ready().call("library", body("botId" to botId)).jsonObject
    val items = response.getValue("items").jsonArray.mapNotNull { (it as? JsonObject)?.let(LibraryItem::decode) }
    val artifacts = items.filterIsInstance<LibraryItem.ArtifactItem>().map { it.artifact }
    mutableState.update { it.copy(library = it.library + (botId to items), artifacts = artifacts.fold(it.artifacts, ArtifactCache::upsert)) }
}

/**
 * Reads an artifact's HTML unless the newest version known (`announced`: the one its card names) is here already; one
 * published while it was read is read next. A failure stays with the artifact, for its card and viewer to show.
 */
fun AppStore.loadArtifact(botId: String, id: String, announced: Long = 0) {
    loadViewerPreferences()
    if (!state.value.artifacts.needsRead(id, announced)) return
    action("artifact:$id") {
        val owner = artifactOwner(id, botId)
        updateArtifacts { it.copy(failures = it.failures - id) }
        try {
            readArtifact(owner, id)
            if (state.value.artifacts.needsRead(id)) readArtifact(owner, id)
        } catch (error: CancellationException) { throw error }
        catch (error: Exception) { updateArtifacts { it.fail(id, error.message ?: "Couldn't read the artifact.") } }
    }
}

private suspend fun AppStore.readArtifact(botId: String, id: String): String {
    val (artifact, html) = HostFiles(ready()).readArtifact(botId, id)
    updateArtifacts { it.store(artifact, html) }
    return html
}

fun AppStore.renameArtifact(botId: String, id: String, title: String) = action("rename-artifact:$id") {
    val owner = artifactOwner(id, botId)
    val response = ready().call("renameArtifact", buildJsonObject { put("botId", owner); put("artifactId", id); put("title", title) }).jsonObject
    updateArtifacts { it.upsert(Artifact.decode(response.getValue("artifact"))) }
}

/** The artifact's corner label (`watermarkArtifact`); an empty text removes it. */
fun AppStore.watermarkArtifact(botId: String, id: String, text: String) = action("watermark-artifact:$id") {
    val owner = artifactOwner(id, botId)
    val response = ready().call("watermarkArtifact", buildJsonObject {
        put("botId", owner); put("artifactId", id); put("text", text)
    }).jsonObject
    updateArtifacts { it.upsert(Artifact.decode(response.getValue("artifact"))) }
}

/** Pins the artifact to the top of the Library, or unpins it. `updatedAt` stays, so the version shown does too. */
fun AppStore.pinArtifact(botId: String, id: String, pinned: Boolean) = action("pin-artifact:$id") {
    val owner = artifactOwner(id, botId)
    val response = ready().call("pinArtifact", buildJsonObject { put("botId", owner); put("artifactId", id); put("pinned", pinned) }).jsonObject
    updateArtifacts { it.upsert(Artifact.decode(response.getValue("artifact"))) }
}

/** Where the artifact is in the user's review (`setArtifactApproval`); approving it takes it off the review list.
 *  `note` is what you say with the verdict; the bot reads it in its chat. */
fun AppStore.setArtifactApproval(botId: String, id: String, approval: ArtifactApproval, note: String? = null) = action("artifact-approval:$id") {
    val owner = artifactOwner(id, botId)
    val trimmed = note?.trim()?.takeIf { it.isNotEmpty() }
    val response = ready().call("setArtifactApproval", buildJsonObject {
        put("botId", owner); put("artifactId", id); put("approval", approval.wire)
        trimmed?.let { put("note", it) }
    }).jsonObject
    val updated = Artifact.decode(response.getValue("artifact"))
    mutableState.update { state ->
        state.copy(
            artifacts = state.artifacts.upsert(updated),
            artifactReviews = state.artifactReviews.filterNot { it.botId == updated.botId && it.artifactId == updated.id },
        )
    }
}

/**
 * One slide of a deck, by its position in its slides (0-based): the deck is approved once every slide is
 * (`setSlideApproval`), and approving it takes it off the review list.
 */
fun AppStore.setSlideApproval(botId: String, id: String, index: Int) = action("slide-approval:$id:$index") {
    val owner = artifactOwner(id, botId)
    val response = ready().call("setSlideApproval", buildJsonObject {
        put("botId", owner); put("artifactId", id); put("index", index); put("approval", ArtifactApproval.Approved.wire)
    }).jsonObject
    val updated = Artifact.decode(response.getValue("artifact"))
    mutableState.update { state ->
        state.copy(
            artifacts = state.artifacts.upsert(updated),
            artifactReviews = state.artifactReviews.filterNot { it.botId == updated.botId && it.artifactId == updated.id },
        )
    }
}

/** The artifacts waiting for the user's review, newest first (`reviewItems`); `botId` limits it to one bot. */
fun AppStore.loadArtifactReviews(botId: String? = null, projectId: String? = null, approval: ArtifactApproval? = null) =
    action("artifact-reviews:${botId ?: "all"}") {
    val response = ready().call("reviewItems", buildJsonObject {
        if (botId != null) put("botId", botId)
        if (projectId != null) put("projectId", projectId)
        if (approval != null) put("approval", approval.wire)
    }).jsonObject
    val items = WireJson.decodeFromJsonElement<List<ArtifactReviewItem>>(response.getValue("items"))
    mutableState.update { it.copy(artifactReviews = items) }
}

/** The artifact's saved versions, newest first. */
internal suspend fun AppStore.artifactVersions(botId: String, id: String): List<ArtifactVersion> {
    val owner = artifactOwner(id, botId)
    val response = ready().call("artifactVersions", buildJsonObject { put("botId", owner); put("artifactId", id) }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("versions"))
}

/** The artifact's public links, newest first (`artifactLinks`); expired and revoked ones carry no URL. */
internal suspend fun AppStore.artifactPublicLinks(botId: String, id: String): List<ArtifactPublicLink> {
    val owner = artifactOwner(id, botId)
    val response = ready().call("artifactLinks", buildJsonObject { put("botId", owner); put("artifactId", id) }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("links"))
}

/** Uploads the version shown as a public HTTPS snapshot (`publishArtifactLink`); a 5 MiB upload may take a while. */
internal suspend fun AppStore.publishArtifactLink(botId: String, id: String, days: Int): ArtifactPublicLinkCreated {
    val owner = artifactOwner(id, botId)
    val response = ready().call("publishArtifactLink", buildJsonObject {
        put("botId", owner); put("artifactId", id); put("days", days)
    }, 90_000)
    return WireJson.decodeFromJsonElement(response)
}

/** Stops a public link at once (`revokeArtifactLink`). */
internal suspend fun AppStore.revokeArtifactLink(botId: String, id: String, linkId: String) {
    val owner = artifactOwner(id, botId)
    ready().call("revokeArtifactLink", buildJsonObject { put("botId", owner); put("artifactId", id); put("linkId", linkId) })
}

/** The chat's artifacts whose title or text holds [query] (`searchArtifacts`). */
internal suspend fun AppStore.searchArtifacts(botId: String, query: String): List<ArtifactSearchItem> {
    val response = ready().call("searchArtifacts", buildJsonObject { put("botId", botId); put("query", query) }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("items"))
}

/** The chat's artifact collections (`collections`), newest change first. */
internal suspend fun AppStore.artifactCollections(botId: String): List<ArtifactCollection> {
    val response = ready().call("collections", buildJsonObject { put("botId", botId) }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("collections"))
}

/** Saves a collection (`setCollection`); an empty list of artifacts removes it. */
internal suspend fun AppStore.setArtifactCollection(botId: String, name: String, artifactIds: List<String>): List<ArtifactCollection> {
    val response = ready().call("setCollection", buildJsonObject {
        put("botId", botId)
        put("name", name)
        put("artifactIds", buildJsonArray { artifactIds.forEach { add(it) } })
    }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("collections"))
}

/** The bot that owns an artifact, whatever chat it is in (`resolveArtifact`), for a link inside one. */
internal suspend fun AppStore.resolveArtifact(id: String): Artifact {
    val response = ready().call("resolveArtifact", buildJsonObject { put("artifactId", id) }).jsonObject
    return Artifact.decode(response.getValue("artifact")).also { updateArtifacts { cache -> cache.upsert(it) } }
}

/** The artifact's anchored comments, newest first. */
internal suspend fun AppStore.artifactComments(botId: String, id: String): List<ArtifactComment> {
    val owner = artifactOwner(id, botId)
    val response = ready().call("artifactComments", buildJsonObject { put("botId", owner); put("artifactId", id) }).jsonObject
    return WireJson.decodeFromJsonElement(response.getValue("comments"))
}

/** Stores a comment against one node of the artifact (a CSS selector) or its page. */
internal suspend fun AppStore.addArtifactComment(botId: String, id: String, selector: String, text: String, shot: String? = null): ArtifactComment {
    val owner = artifactOwner(id, botId)
    val response = ready().call("addArtifactComment", buildJsonObject {
        put("botId", owner)
        put("artifactId", id)
        put("selector", selector)
        put("text", text)
        if (shot != null) put("shot", shot)
    }).jsonObject
    return WireJson.decodeFromJsonElement<ArtifactComment>(response.getValue("comment"))
}

/** A comment's cropped screenshot, base64 PNG (`readArtifactCommentShot`). */
internal suspend fun AppStore.readArtifactCommentShot(botId: String, id: String, commentId: String): ByteArray {
    val owner = artifactOwner(id, botId)
    val response = ready().call("readArtifactCommentShot", buildJsonObject {
        put("botId", owner); put("artifactId", id); put("commentId", commentId)
    }).jsonObject
    return java.util.Base64.getDecoder().decode(response.getValue("data").jsonPrimitive.content)
}

/** Signs the version shown with this computer's identity (`signArtifact`). */
fun AppStore.signArtifact(botId: String, id: String) = action("sign-artifact:$id") {
    val owner = artifactOwner(id, botId)
    val response = ready().call("signArtifact", buildJsonObject { put("botId", owner); put("artifactId", id) }).jsonObject
    updateArtifacts { it.upsert(Artifact.decode(response.getValue("artifact"))) }
}

/** Whether the version shown still matches its signature (`verifyArtifact`). */
internal suspend fun AppStore.verifyArtifact(botId: String, id: String): ArtifactVerification {
    val owner = artifactOwner(id, botId)
    val response = ready().call("verifyArtifact", buildJsonObject { put("botId", owner); put("artifactId", id) })
    val answer = WireJson.decodeFromJsonElement<ArtifactVerification>(response)
    updateArtifacts { it.upsert(answer.artifact) }
    return answer
}

/** A URL an artifact asked for, fetched by the host under its egress policy (`artifactFetch`). */
internal suspend fun AppStore.artifactFetch(botId: String, url: String, method: String? = null, body: JsonElement? = null): ArtifactFetchAnswer {
    val answer = ready().call("artifactFetch", buildJsonObject {
        put("botId", botId)
        put("url", url)
        if (method != null) put("method", method)
        if (body != null) put("body", body)
    })
    return WireJson.decodeFromJsonElement(answer)
}

/** The viewers' motion choice on this computer (`viewerPreferences`), read once; an older host keeps the app's own. */
fun AppStore.loadViewerPreferences() {
    if (viewerPreferencesAsked || state.value.loading) return
    viewerPreferencesAsked = true
    action("viewer-preferences") {
        try {
            val response = ready().call("viewerPreferences").jsonObject
            val reduced = response["reducedMotion"]?.jsonPrimitive?.booleanOrNull ?: false
            updateArtifacts { it.copy(reducedMotion = reduced) }
        } catch (cancelled: CancellationException) {
            viewerPreferencesAsked = false
            throw cancelled
        } catch (_: Exception) {
            // An older host has no such method: the viewer keeps the artifact's own animation.
            viewerPreferencesAsked = false
        }
    }
}

/** Stills every artifact's own animation and transitions, or lets it run (`setViewerPreferences`). */
fun AppStore.setReducedMotion(on: Boolean) = action("set-viewer-preferences") {
    val response = ready().call("setViewerPreferences", buildJsonObject { put("reducedMotion", on) }).jsonObject
    val reduced = response["reducedMotion"]?.jsonPrimitive?.booleanOrNull ?: on
    updateArtifacts { it.copy(reducedMotion = reduced) }
}

/**
 * A form an artifact filled in: sent as the user's message, quoting its card (`replyTo`). Without a card there is
 * nothing to reply to, so the viewer says so instead of inventing one.
 */
fun AppStore.sendArtifactForm(botId: String, quote: ReplyQuote, values: JsonObject) {
    val nonce = UUID.randomUUID().toString()
    val send = PendingSend(nonce, botId, "", System.currentTimeMillis(), replyTo = quote, form = values)
    action("save:$nonce") {
        savePending(send)
        deliver(send)
    }
}

/** Makes an earlier version current again (the state it replaces is saved first), and reads its HTML here. */
internal suspend fun AppStore.restoreArtifact(botId: String, id: String, at: Long) {
    val owner = artifactOwner(id, botId)
    val response = ready().call("restoreArtifact", buildJsonObject { put("botId", owner); put("artifactId", id); put("at", at) }).jsonObject
    updateArtifacts { it.upsert(Artifact.decode(response.getValue("artifact"))) }
    loadArtifact(owner, id)
}

/** Deletes the artifact and its versions (its cards stay in the chat) and reads the Library again. */
fun AppStore.deleteArtifact(botId: String, id: String) = action("delete-artifact:$id") {
    ready().call("deleteArtifact", buildJsonObject { put("botId", artifactOwner(id, botId)); put("artifactId", id) })
    updateArtifacts { it.remove(id) }
    readLibrary(botId)
}

/** The system share sheet with the artifact's newest HTML as `<title>.html`, from this phone's copy. */
fun AppStore.shareArtifact(botId: String, id: String, title: String) = action("share-artifact:$id") {
    val owner = artifactOwner(id, botId)
    val cache = state.value.artifacts
    val html = cache.html[id]?.takeUnless { cache.needsRead(id) }?.text ?: readArtifact(owner, id)
    shareArtifactBytes(title, html.toByteArray(), "html")
}

/** The system share sheet with the artifact's HTML from the computer (`exportArtifact`), as `<title>.html`. */
fun AppStore.exportArtifactHtml(botId: String, id: String, title: String) = action("export-artifact:$id") {
    val export = HostFiles(ready()).exportArtifact(artifactOwner(id, botId), id)
    updateArtifacts { it.store(export.artifact, export.bytes.toString(Charsets.UTF_8)) }
    shareArtifactBytes(export.artifact.title.ifBlank { title }, export.bytes, "html")
}

/** The system share sheet with a PDF or PNG the computer rendered (`exportArtifactFile`). */
fun AppStore.exportArtifactFile(botId: String, id: String, title: String, format: String) =
    action("export-artifact-file:$id:$format") {
        val export = HostFiles(ready()).exportArtifactFile(artifactOwner(id, botId), id, format)
        updateArtifacts { it.upsert(export.artifact) }
        shareArtifactBytes(export.artifact.title.ifBlank { title }, export.bytes, format)
    }

/** Writes one export in a folder of its own for the share sheet, then opens it. */
private suspend fun AppStore.shareArtifactBytes(title: String, bytes: ByteArray, extension: String) {
    val file = withContext(Dispatchers.IO) {
        File(attachments.shareFolder().apply { mkdirs() }, artifactFileName(title, extension)).apply { writeBytes(bytes) }
    }
    attachments.open(file, file.name)
}

/** `<title>.<extension>`, a name the share sheet can hand out: no folders, at most 200 bytes. */
internal fun artifactFileName(title: String, extension: String = "html"): String {
    var name = title.replace('/', '-').replace('\\', '-')
    val suffix = ".$extension"
    while (name.toByteArray().size > MAX_NAME_BYTES - suffix.length) name = name.dropLast(1)
    return AttachmentFiles.cleanName("$name$suffix")
}

private const val MAX_NAME_BYTES = 200
