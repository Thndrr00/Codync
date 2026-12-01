package com.codync.android

import com.codync.android.core.*
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull

/** Where a link lands once everything open is closed: the roster, or a sheet over it. */
enum class LinkPage { Bots, Usage, Computers, Settings, Extensions }

/** Everything the UI renders for the active account and its computer; `AppStore` owns the only writer. */
data class AppState(
    val contextId: String = "local",
    val generation: Int = 0,
    val account: AccountState = AccountState(),
    val cloudComputers: List<CloudComputer> = emptyList(),
    val access: AccessTicket? = null,
    val approvedAccess: Map<String, String> = emptyMap(),
    /** The account computer an access request is running for: one at a time. */
    val askingAccess: String? = null,
    val tasks: Boolean = true,
    val setupComplete: Boolean = false,
    val loading: Boolean = true,
    val pairing: Boolean = false,
    val computers: List<Computer> = emptyList(),
    val bots: List<Bot> = emptyList(),
    val rosterLoaded: Boolean = false,
    val mirrorRevision: Long = 0,
    val entries: List<Entry> = emptyList(),
    val pending: List<PendingSend> = emptyList(),
    val drafts: Map<String, ComposerDraft> = emptyMap(),
    /** The host's draft and reading position for each chat, shared with every device. */
    val syncedChats: Map<String, SyncedChat> = emptyMap(),
    /** A draft another device changed while this one had newer text. */
    val draftConflicts: Map<String, SyncedChat> = emptyMap(),
    /** Work written while the computer was unreachable (approvals, routines, drafts, reading). */
    val offlineOperations: List<OfflineOperation> = emptyList(),
    val uploadProgress: Map<String, Int> = emptyMap(),
    /** Files bots shared that this phone is downloading, has downloaded or couldn't, by file ID. */
    val fileDownloads: Map<String, FileDownloadState> = emptyMap(),
    /** A downloaded file whose share sheet waits for its conversation to be on screen again. */
    val export: FileExport? = null,
    /** Content shared from another app, waiting for the user to pick a bot. */
    val incomingShare: IncomingShare? = null,
    val usage: JsonObject = JsonObject(emptyMap()),
    val hello: JsonObject? = null,
    val connection: LinkState = LinkState.Connecting,
    val actualConnection: LinkState = LinkState.Connecting,
    val selectedBot: String? = null,
    /** A notification or widget led to a computer no longer on this phone: its empty state is open in place of a chat. */
    val removedComputer: Boolean = false,
    /** The document conversation (`doc:<id>`) open over the selected bot's chat. */
    val thread: String? = null,
    val navigationRequest: Int = 0,
    val navigationPage: LinkPage = LinkPage.Bots,
    val trace: Boolean = false,
    val busy: Set<String> = emptySet(),
    val historyComplete: Set<String> = emptySet(),
    val routines: Map<String, RoutineListing> = emptyMap(),
    /** Each bot's routine-flow canvas as last fetched, and the newest `routineFlow` rev heard for it (a canvas on screen loads again when it moves). */
    val flows: Map<String, FlowCanvas> = emptyMap(),
    val flowRevs: Map<String, Long> = emptyMap(),
    /** The computer's artifacts this phone has seen, with the HTML of the ones shown. */
    val artifacts: ArtifactCache = ArtifactCache(),
    /** The artifacts waiting for the user's review (`reviewItems`), newest first. */
    val artifactReviews: List<ArtifactReviewItem> = emptyList(),
    /** Each chat's Library as last fetched, by chat ID (its artifacts as `artifacts` has them). */
    val library: Map<String, List<LibraryItem>> = emptyMap(),
    val plugins: PluginListing? = null,
    /** The host's design-system catalog for the bot editor; empty from an older host. */
    val designSystems: List<DesignSystem> = emptyList(),
    /** The OpenDesign projects the bot editor picks from; empty without a design source or from an older host. */
    val designProjects: List<DesignProject> = emptyList(),
    /** The design projects shared with this computer's team (`designProjectsShared`); empty from an older host. */
    val sharedDesignProjects: List<SharedDesignProject> = emptyList(),
    val voice: VoiceCallViewState? = null,
    /** The computer's remote screen (`null`: the host predates it). */
    val screen: ScreenState? = null,
    /** The computer's network as phones see it (`null`: the host predates it). */
    val network: NetworkView? = null,
    /** The remote screen viewer is open (`codync://screen`, the chat header, Computers). */
    val screenRequest: ScreenRequest? = null,
    /** The host sent data this app can't read even after fetching everything again. */
    val unreadable: Boolean = false,
    /** The update this phone asked of a computer that's behind (`requestHostUpdate`). */
    val hostUpdate: HostUpdate? = null,
    val error: String? = null,
    /** An artifact a widget link asked to open; its chat takes it and clears it. */
    val openArtifact: OpenArtifact? = null,
    /** A message the command palette opened; its chat places it and clears it. */
    val focusEntry: String? = null,
    /** A routine the command palette opened; its chat shows it and clears it. */
    val openRoutine: OpenRoutine? = null,
) {
    /** Connection alone cannot make a cached roster current before event catch-up. */
    internal val widgetBotsCurrent: Boolean get() {
        val head = hello?.get("rev")?.jsonPrimitive?.longOrNull ?: return false
        return !loading && rosterLoaded && actualConnection is LinkState.Ready && mirrorRevision >= head
    }
}
