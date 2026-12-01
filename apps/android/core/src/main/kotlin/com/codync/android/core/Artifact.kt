package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.decodeFromJsonElement

/**
 * A self-contained HTML document a bot published for the user (`host/src/chat/artifacts.rs`). Its HTML comes from
 * `readArtifact`; publishing again under the same id replaces it and moves `updatedAt`.
 */
@Serializable data class Artifact(
    val id: String,
    val botId: String,
    val title: String,
    val size: Long,
    val sha256: String = "",
    val createdAt: Long = 0,
    val updatedAt: Long = 0,
    /** Its newest card in the bot's chat, what a message about the artifact replies to; null when no card was posted
     *  (a routine run, a group chat or another bot's request). */
    val entryId: String? = null,
    /** The bot turn that published the version shown; null from an older host. */
    val turn: Long? = null,
    /** The user pinned it to the top of the Library. An older host leaves it out. */
    val pinned: Boolean = false,
    /** A page the viewer scrolls, or a deck it pages through. An older host leaves it out. */
    val kind: ArtifactKind = ArtifactKind.Page,
    /** A deck's slides in order; empty for a page. */
    val slides: List<ArtifactSlide> = emptyList(),
    /** A deck's review, slide by slide (`setSlideApproval`), by position in [slides] (0-based). The artifact is
     *  approved only when every slide is; empty from an older host. */
    val slideApproval: List<ArtifactSlideApproval> = emptyList(),
    /** Where it is in the user's review. An older host leaves it out (approved). */
    val approval: ArtifactApproval = ArtifactApproval.Approved,
    /** Where the computer keeps its HTML; null from an older host. Its bot reads it to implement the design. */
    val path: String? = null,
    /** What it follows (a design system, an OpenDesign project, a template); null from an older host. */
    val provenance: ArtifactProvenance? = null,
    /** This computer's signature over the version shown (`signArtifact`); null from an older host or an unsigned one. */
    val signature: ArtifactSignature? = null,
    /** A corner label the viewer and PDF or PNG exports carry (`watermarkArtifact`); null from an older host. */
    val watermark: String? = null,
) {
    /** A deck's slides; a page (or an artifact from an older host) has none. */
    val deckSlides: List<ArtifactSlide> get() = if (kind == ArtifactKind.Deck) slides else emptyList()

    /** Whether it is waiting for the user's look (a draft or in review). */
    val needsReview: Boolean get() = approval != ArtifactApproval.Approved

    /** Whether the slide at [index] (0-based, as [slides] is) is approved; the deck is approved once all are. */
    fun isSlideApproved(index: Int): Boolean = slideApproval.any { it.index == index && it.status == ArtifactApproval.Approved }

    /**
     * The message its bot gets when the user asks to implement the design: which artifact it is, where its HTML is, and
     * what to do with it. Its own tools make the branch and the PR; the app only carries the spec into its chat.
     */
    val implementationPrompt: String
        get() {
            val html = path?.let { "Read its HTML at $it" } ?: "Read its HTML with list_artifacts"
            return "Implement the artifact \"$title\" (id $id) as real code in this workspace. $html, create a branch, " +
                "make the smallest set of changes, run the project's checks, and open a PR if a remote is configured; " +
                "otherwise summarize the diff."
        }

    companion object {
        const val MAX_BYTES = 5L * 1024 * 1024

        fun decode(value: JsonElement): Artifact = WireJson.decodeFromJsonElement<Artifact>(value).also {
            require(it.id.isNotBlank() && it.botId.isNotBlank() && it.size in 0..MAX_BYTES) { "The computer sent an invalid artifact." }
        }
    }
}

/** What an artifact is: one page its viewer scrolls, or a deck it pages through slide by slide. */
@Serializable enum class ArtifactKind {    @SerialName("page") Page,
    @SerialName("deck") Deck,
}

/**
 * The user's review of an artifact (`setArtifactApproval`): `InReview` asks for a look before it is approved, and
 * publishing a new version of an approved artifact sends it back to `Draft`.
 */
@Serializable enum class ArtifactApproval {
    @SerialName("draft") Draft,
    @SerialName("in_review") InReview,
    @SerialName("changes_requested") ChangesRequested,
    @SerialName("approved") Approved;

    val label: String get() = when (this) {
        Draft -> "Draft"
        InReview -> "In review"
        ChangesRequested -> "Changes requested"
        Approved -> "Approved"
    }

    /** Its name on the wire, as `setArtifactApproval` takes it. */
    val wire: String get() = when (this) {
        Draft -> "draft"
        InReview -> "in_review"
        ChangesRequested -> "changes_requested"
        Approved -> "approved"
    }
}

/** One artifact in the review inbox (`reviewItems`). */
@Serializable data class ArtifactReviewItem(
    val botId: String,
    val artifactId: String,
    val title: String,
    val approval: ArtifactApproval,
    /** The design project its version belongs to, when it names one. */
    val projectId: String? = null,
    /** The bot that made it, as the user sees it. */
    val author: String = "",
    /** When it was last published (epoch ms). */
    val at: Long = 0,
    /** How long ago that was, in ms. */
    val age: Long = 0,
)

/** A signature made with this computer's identity (`signArtifact`) over one artifact version. */
@Serializable data class ArtifactSignature(
    /** `ed25519`, or `sha256` where this computer had no signing key. */
    val algorithm: String = "",
    /** The public key that verifies it, or the computer id for the fallback. */
    val keyId: String = "",
    val sha256: String = "",
    val signature: String = "",
    val signedAt: Long = 0,
)

/** A URL an artifact asked for (`artifactFetch`): JSON when the answer said so, text otherwise, at most 1 MB. */
@Serializable data class ArtifactFetchAnswer(
    val status: Int = 0,
    val contentType: String = "",
    val bytes: Int = 0,
    val json: JsonElement? = null,
    val text: String? = null,
)

/** What `verifyArtifact` says about the version shown. */
@Serializable data class ArtifactVerification(val valid: Boolean = false, val reason: String = "", val artifact: Artifact)

/** One slide of a deck: the title its viewers list, and the speaker notes shown under it. */
@Serializable data class ArtifactSlide(val title: String = "", val notes: String? = null)

/** What an artifact follows, recorded when that version was published (`host/src/chat/artifacts.rs`). */
@Serializable data class ArtifactProvenance(
    val designSystem: String? = null,
    val designProject: String? = null,
    val template: String? = null,
    val at: Long = 0,
) {
    /** "Follows Terminal · OpenDesign acme"; null when it follows none. */
    val line: String?
        get() {
            val parts = listOfNotNull(designSystem, designProject?.let { "OpenDesign $it" }, template)
            if (parts.isEmpty()) return null
            val text = parts.joinToString(" · ")
            return if (designSystem == null) text else "Follows $text"
        }
}

/** The artifact a `codync://artifact/<id>` link inside an artifact names, when it is one. */
fun artifactLinkId(url: String): String? {
    val match = Regex("""^codync://artifact/([0-9a-f-]{36})/?$""", RegexOption.IGNORE_CASE).matchEntire(url.trim()) ?: return null
    return match.groupValues[1].lowercase()
}

/** One slide's place in its deck's review (`setSlideApproval`), by its position in the deck's slides (0-based). */
@Serializable data class ArtifactSlideApproval(val index: Int = 0, val status: ArtifactApproval = ArtifactApproval.InReview)

/** How a message about artifact `artifactId` quotes its card (`entryId`) until the computer's own quote arrives. */
fun artifactQuote(entryId: String, botId: String, artifactId: String, title: String) = ReplyQuote(entryId, botId, "Artifact: $title", artifactId)

/** The draft of the message box under an artifact, apart from its chat's (deleting the bot drops both). */
fun artifactDraftKey(botId: String, artifactId: String) = "$botId/artifact/$artifactId"

/** The first host with artifacts and the Library. */
const val ARTIFACTS_HOST = "2.25.0"

/** Whether the computer's host has the Library; an older one has no `library` method, so the app leaves it out. */
fun hasLibrary(hostVersion: String?): Boolean = hostVersion != null && !AppVersion.isBelow(hostVersion, ARTIFACTS_HOST)

/** What an artifact card in the chat carries (`data.artifact`): the artifact and the version it announced. */
@Serializable data class ArtifactCard(
    val id: String,
    val title: String = "",
    val updatedAt: Long = 0,
    /** A deck's kind and slides, so its card counts them before the details arrive. */
    val kind: ArtifactKind? = null,
    val slides: List<ArtifactSlide> = emptyList(),
    /** Its approval when the card was posted; an older host leaves it out (approved). */
    val approval: ArtifactApproval? = null,
)

/** One saved version of an artifact's HTML (`artifactVersions`): the HTML a publish replaced, kept to go back to. */
@Serializable data class ArtifactVersion(val at: Long, val size: Long = 0, val sha256: String = "", val title: String = "", val turn: Long? = null)

/** Where a public link is in its life (`artifactLinks`): live, past its expiry, or revoked. */
@Serializable enum class ArtifactPublicLinkState {
    @SerialName("active") Active,
    @SerialName("expired") Expired,
    @SerialName("revoked") Revoked;

    /** What the apps call it. */
    val label: String get() = when (this) {
        Active -> "Active"
        Expired -> "Expired"
        Revoked -> "Revoked"
    }
}

/**
 * One "Anyone with the link" link (`artifactLinks`). [url] is the capability and comes only while the link is active;
 * an expired or revoked link is history without a token.
 */
@Serializable data class ArtifactPublicLink(
    val id: String,
    val createdAt: Long = 0,
    val expiresAt: Long = 0,
    val state: ArtifactPublicLinkState = ArtifactPublicLinkState.Expired,
    val url: String? = null,
)

/** A new public link (`publishArtifactLink`): its URL is the capability, so copy it and keep it safe. */
@Serializable data class ArtifactPublicLinkCreated(val id: String = "", val url: String = "", val expiresAt: Long = 0)

/** One artifact a Library search found (`searchArtifacts`): where the words are, and a line around them. */
@Serializable data class ArtifactSearchItem(
    val artifactId: String,
    val botId: String = "",
    val title: String = "",
    val snippet: String = "",
    val at: Long = 0,
)

/** A named group of a bot's artifacts (`collections`), newest change first in the list. */
@Serializable data class ArtifactCollection(
    val name: String,
    val rules: String? = null,
    val artifactIds: List<String> = emptyList(),
    val at: Long = 0,
)

/** An artifact's HTML as last read: `updatedAt` names the version it is. */
data class ArtifactHtml(val updatedAt: Long, val text: String)

/**
 * One computer's artifacts: their details by id (from `library`, `readArtifact` and the `artifact` events) and the HTML of the
 * ones shown, read again once a newer version is known.
 */
data class ArtifactCache(
    val details: Map<String, Artifact> = emptyMap(),
    val html: Map<String, ArtifactHtml> = emptyMap(),
    /** Why an artifact's HTML couldn't be read, until it's read again. */
    val failures: Map<String, String> = emptyMap(),
    /** The viewers' motion choice on this computer (`viewerPreferences`). */
    val reducedMotion: Boolean = false,
) {
    /** Older details never replace newer ones; a rename keeps `updatedAt`, so it does. */
    fun upsert(artifact: Artifact): ArtifactCache {
        val known = details[artifact.id]
        return if (known != null && known.updatedAt > artifact.updatedAt) this else copy(details = details + (artifact.id to artifact))
    }

    fun store(artifact: Artifact, text: String): ArtifactCache =
        upsert(artifact).copy(html = html + (artifact.id to ArtifactHtml(artifact.updatedAt, text)), failures = failures - artifact.id)

    fun fail(id: String, message: String): ArtifactCache = copy(failures = failures + (id to message))

    /** Drops an artifact deleted on the computer; its cards stay in the chat, so no title is lost for them. */
    fun remove(id: String): ArtifactCache = copy(details = details - id, html = html - id, failures = failures - id)

    /** The newest version of an artifact known here; `announced` is the version a card names. */
    fun newest(id: String, announced: Long = 0): Long = maxOf(announced, details[id]?.updatedAt ?: 0)

    /** The HTML held is older than the newest version known, or missing. */
    fun needsRead(id: String, announced: Long = 0): Boolean = (html[id]?.updatedAt ?: -1) < newest(id, announced)

    /** A card's title: the artifact's own once it is as new as the card. */
    fun title(card: ArtifactCard): String = details[card.id]?.takeIf { it.updatedAt >= card.updatedAt }?.title ?: card.title

    /** A chat's Library: its bot's artifacts as known here (events keep them current) with the files `listed` names, newest first. */
    fun library(botId: String, listed: List<LibraryItem>): List<LibraryItem> =
        (details.values.filter { it.botId == botId }.map { LibraryItem.ArtifactItem(it.updatedAt, it) } + listed.filter { it !is LibraryItem.ArtifactItem })
            .sortedByDescending { it.at }
}
