package com.codync.android

import android.util.Base64
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.WireJson
import java.io.File
import java.security.MessageDigest
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*

internal const val WORKSPACE_FILE_LIMIT = 100L * 1024 * 1024

/** The host refuses a workspace file above the limit; the phone checks before reading or saving one. */
internal fun workspaceFileTooLarge(size: Long) = size > WORKSPACE_FILE_LIMIT

@Serializable internal data class WorkspaceEntry(
    val name: String, val directory: Boolean, val link: Boolean = false,
    val size: Long = 0, val modified: Long? = null,
)
@Serializable internal data class WorkspaceListing(val items: List<WorkspaceEntry>, val truncated: Boolean = false)
@Serializable internal data class WorkspaceInfo(
    val name: String, val path: String, val size: Long, val sha256: String, val modified: Long? = null,
    val mime: String? = null, val image: Boolean = false, val text: Boolean = true,
)
@Serializable internal data class WorkspacePreview(val text: String? = null, val binary: Boolean = false, val truncated: Boolean = false, val size: Long = 0)
@Serializable internal data class WorkspaceApproval(val approvalId: String, val summary: String, val kind: String)
@Serializable internal data class WorkspaceHistoryEvent(
    val at: Long, val path: String, val from: String? = null, val action: String, val size: Long,
    val sha256: String? = null, val actor: String,
)
@Serializable internal data class WorkspaceHistory(val path: String, val name: String, val events: List<WorkspaceHistoryEvent>, val next: Int? = null, val total: Int? = null)
@Serializable internal data class WorkspaceSnapshot(
    val id: String, val label: String, val reason: String, val createdAt: Long, val files: Int,
    val bytes: Long, val archiveBytes: Long = 0, val skipped: Int = 0,
)
@Serializable internal data class WorkspaceSnapshots(val snapshots: List<WorkspaceSnapshot>, val retention: SnapshotRetention? = null)
@Serializable internal data class SnapshotRetention(val keep: Int = 60, val days: Int? = null, val archiveBytes: Long? = null)
@Serializable internal data class WorkspaceDiffRow(val path: String, val size: Long)
@Serializable internal data class WorkspaceSnapshotDiff(
    val snapshotId: String, val added: List<WorkspaceDiffRow> = emptyList(),
    val modified: List<WorkspaceDiffRow> = emptyList(), val deleted: List<WorkspaceDiffRow> = emptyList(),
    val files: Int = 0, val bytes: Long = 0,
)
@Serializable internal data class GitStatusRow(val path: String, val originalPath: String? = null, val index: String = "", val worktree: String = "", val status: String = "")
@Serializable internal data class GitBranch(val name: String, val current: Boolean = false)
@Serializable internal data class GitCommitSummary(val short: String, val at: Long? = null, val subject: String)
@Serializable internal data class GitCommit(val hash: String, val short: String, val author: String, val at: Long, val subject: String)
@Serializable internal data class GitPanel(
    val available: Boolean, val repository: Boolean, val message: String? = null, val branch: String? = null,
    val branches: List<GitBranch> = emptyList(), val status: List<GitStatusRow> = emptyList(), val clean: Boolean = true,
    val lastCommit: GitCommitSummary? = null, val remote: String? = null, val repositoryName: String? = null,
    val remoteBranches: List<String>? = null, val defaultBranch: String? = null,
    val githubConfigured: Boolean = false, val ahead: Int? = null, val behind: Int? = null,
)
@Serializable internal data class GitLog(val commits: List<GitCommit> = emptyList())
@Serializable internal data class GitDiff(val path: String? = null, val staged: Boolean = false, val diff: String = "", val truncated: Boolean = false)
@Serializable internal data class TerminalTab(
    val id: String, val title: String, val cwd: String, val createdAt: Long, val lastActivity: Long,
    val alive: Boolean, val exit: Int? = null, val size: Int = 0,
)
@Serializable internal data class TerminalTabs(val tabs: List<TerminalTab> = emptyList())
@Serializable internal data class TerminalChunk(
    val id: String, val data: String, val offset: Int, val start: Int = 0, val reset: Boolean = false,
    val alive: Boolean, val exit: Int? = null, val size: Int = 0,
)
@Serializable internal data class TerminalMatch(val line: Int, val text: String)
@Serializable internal data class TerminalSearch(val query: String, val matches: List<TerminalMatch> = emptyList(), val truncated: Boolean = false)
@Serializable internal data class HealthAgent(val botId: String, val botName: String, val pid: Int, val rss: Long)
@Serializable internal data class HealthReading(
    val ramTotal: Long? = null, val ramFree: Long? = null, val cpu: Double? = null,
    val diskTotal: Long? = null, val diskFree: Long? = null, val ramUsedPercent: Int? = null,
    val level: String? = null, val agents: List<HealthAgent> = emptyList(),
)
@Serializable internal data class HealthService(val id: String, val name: String, val state: String, val pid: Int? = null, val rss: Long? = null, val cpu: Double? = null)
@Serializable internal data class DiskUse(val id: String, val label: String, val path: String, val bytes: Long)
@Serializable internal data class ComputerDisk(val services: List<DiskUse> = emptyList(), val total: Long = 0)
@Serializable internal data class LargeWorkspaceFile(val path: String, val size: Long, val name: String)
@Serializable internal data class ListeningPort(val address: String, val port: Int? = null, val pid: Int? = null, val process: String? = null)
@Serializable internal data class ListeningPorts(val ports: List<ListeningPort> = emptyList(), val note: String? = null)
@Serializable internal data class CleanupCandidate(val id: String, val kind: String, val label: String, val name: String, val path: String, val size: Long)
@Serializable internal data class CleanupPlan(val candidates: List<CleanupCandidate> = emptyList(), val bytes: Long = 0)
@Serializable internal data class ComputerHealthPanel(
    val health: HealthReading, val diskTotal: Long? = null, val diskFree: Long? = null,
    val services: List<HealthService> = emptyList(), val disk: ComputerDisk = ComputerDisk(),
    val largeFiles: List<LargeWorkspaceFile> = emptyList(), val ports: ListeningPorts = ListeningPorts(),
    val cleanup: CleanupPlan = CleanupPlan(),
)

/**
 * One bot's computer tools on Android: the file manager, snapshots, git, read-only terminals and health,
 * plus the approval a destructive action waits on. The host owns every check and every change.
 */
internal class WorkspaceToolsModel(private val botId: String, private val store: AppStore,
    private val scope: CoroutineScope, private val generation: Int) {
    var summary by mutableStateOf<ComputerPanelSnapshot?>(null); private set
    var files by mutableStateOf<List<WorkspaceEntry>>(emptyList()); private set
    var path by mutableStateOf(""); private set
    var preview by mutableStateOf<WorkspacePreview?>(null); private set
    var info by mutableStateOf<WorkspaceInfo?>(null); private set
    var previewImage by mutableStateOf<ByteArray?>(null); private set
    var history by mutableStateOf<List<WorkspaceHistoryEvent>>(emptyList()); private set
    var historyNext by mutableStateOf<Int?>(null); private set
    var historyTotal by mutableStateOf(0); private set
    var snapshots by mutableStateOf<List<WorkspaceSnapshot>>(emptyList()); private set
    var retention by mutableStateOf<SnapshotRetention?>(null); private set
    var diff by mutableStateOf<WorkspaceSnapshotDiff?>(null); private set
    var selectedSnapshot by mutableStateOf<String?>(null); private set
    var git by mutableStateOf<GitPanel?>(null); private set
    var gitLog by mutableStateOf<List<GitCommit>>(emptyList()); private set
    var gitDiff by mutableStateOf<GitDiff?>(null); private set
    var tabs by mutableStateOf<List<TerminalTab>>(emptyList()); private set
    var selectedTab by mutableStateOf<String?>(null); private set
    var terminalOutput by mutableStateOf(""); private set
    var terminalAlive by mutableStateOf(false); private set
    var terminalExit by mutableStateOf<Int?>(null); private set
    var matches by mutableStateOf<List<TerminalMatch>>(emptyList()); private set
    var health by mutableStateOf<ComputerHealthPanel?>(null); private set
    var pending by mutableStateOf<WorkspaceApproval?>(null); private set
    var loading by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set
    var notice by mutableStateOf<String?>(null); private set
    var uploadName by mutableStateOf<String?>(null); private set
    var uploadProgress by mutableStateOf(0f); private set
    var uploadFailure by mutableStateOf<String?>(null); private set
    private var uploadJob: Triple<String, String, ByteArray>? = null
    private var historyTarget: String = ""
    private var terminalSince = 0
    private var sequence = 0

    private fun active() = store.state.value.generation == generation && !store.state.value.loading
    private suspend fun call(method: String, values: JsonObject = buildJsonObject {}, timeoutMillis: Long = 30_000): JsonObject =
        store.hostQuery(method, JsonObject(values + ("botId" to JsonPrimitive(botId))), timeoutMillis, generation).jsonObject

    private fun fail(failure: Exception) {
        error = failure.message ?: "The computer couldn't finish that."
    }

    fun loadSummary() {
        if (!active()) return
        scope.launch {
            try {
                val value = call("computerPanel")
                summary = WireJson.decodeFromJsonElement<ComputerPanelSnapshot>(value)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun load(path: String? = null) {
        if (!active() || loading) return
        val folder = path ?: this.path
        val asked = ++sequence
        loading = true; error = null
        scope.launch {
            try {
                val value = call("listComputerFiles", buildJsonObject { put("path", folder) })
                if (asked != sequence || !active()) return@launch
                files = WireJson.decodeFromJsonElement<WorkspaceListing>(value).items
                this@WorkspaceToolsModel.path = folder
                preview = null; info = null; previewImage = null; history = emptyList()
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { if (asked == sequence) fail(failure) }
            finally { if (asked == sequence) loading = false }
        }
    }

    fun open(entry: WorkspaceEntry) {
        if (entry.directory) { load(join(entry.name)); return }
        if (!active()) return
        val asked = ++sequence
        loading = true; error = null; preview = null; previewImage = null
        scope.launch {
            try {
                val target = join(entry.name)
                val saved = WireJson.decodeFromJsonElement<WorkspaceFileInfo>(call("workspaceFileInfo", buildJsonObject { put("path", target) }))
                val text = WireJson.decodeFromJsonElement<WorkspacePreview>(call("previewWorkspaceFile", buildJsonObject { put("path", target) }))
                if (asked != sequence || !active()) return@launch
                info = saved; preview = text; history = emptyList()
                if (saved.image && saved.size <= 20 * 1024 * 1024) previewImage = fetchData(target, saved.size, saved.sha256)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { if (asked == sequence) fail(failure) }
            finally { if (asked == sequence) loading = false }
        }
    }

    fun loadHistory(target: String) {
        if (!active()) return
        historyTarget = target
        history = emptyList(); historyNext = null; historyTotal = 0
        appendHistoryPage(target, 0)
    }

    /** Older changes append to the list already on screen. */
    fun loadOlderHistory() {
        val next = historyNext ?: return
        if (historyTarget.isEmpty()) return
        appendHistoryPage(historyTarget, next)
    }

    private fun appendHistoryPage(target: String, before: Int) {
        scope.launch {
            try {
                val body = buildJsonObject { put("path", target); if (before > 0) put("before", before) }
                val answer = WireJson.decodeFromJsonElement<WorkspaceHistory>(call("workspaceFileHistory", body))
                history = if (before == 0) answer.events else history + answer.events
                historyNext = answer.next
                historyTotal = answer.total ?: history.size
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun report(message: String) {
        error = message
    }

    fun upload(name: String, data: ByteArray) {
        if (!active() || busy) return
        if (workspaceFileTooLarge(data.size.toLong())) {
            error = "A workspace file is at most 100 MiB."
            return
        }
        uploadJob = Triple(java.util.UUID.randomUUID().toString().replace("-", ""), join(name), data)
        runUpload(name)
    }

    /** Retries the failed upload from the byte the host already holds. */
    fun retryUpload() {
        val job = uploadJob ?: return
        if (!active() || busy || uploadFailure == null) return
        uploadProgress = 0f
        runUpload(job.second.substringAfterLast('/'))
    }

    fun dismissUpload() {
        uploadJob = null; uploadName = null; uploadProgress = 0f; uploadFailure = null
    }

    private fun runUpload(name: String) {
        val (id, target, data) = uploadJob ?: return
        busy = true; error = null; uploadName = name; uploadFailure = null
        scope.launch {
            try {
                var offset = resumePosition(id, target)
                uploadProgress = if (data.isEmpty()) 1f else offset.toFloat() / data.size
                while (offset < data.size) {
                    val end = minOf(offset + 384 * 1024, data.size)
                    val part = data.copyOfRange(offset, end)
                    call("uploadWorkspaceFile", buildJsonObject {
                        put("path", target); put("uploadId", id); put("offset", offset)
                        put("data", Base64.encodeToString(part, Base64.NO_WRAP)); put("done", end >= data.size)
                    }, 60_000)
                    offset = end
                    uploadProgress = if (data.isEmpty()) 1f else offset.toFloat() / data.size
                }
                if (data.isEmpty()) {
                    call("uploadWorkspaceFile", buildJsonObject {
                        put("path", target); put("uploadId", id); put("offset", 0)
                        put("data", ""); put("done", true)
                    }, 60_000)
                }
                notice = "Uploaded $name"
                uploadJob = null
                load(this@WorkspaceToolsModel.path)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { uploadFailure = failure.message ?: "The upload failed."; fail(failure) }
            finally { uploadName = null; uploadProgress = 0f; busy = false }
        }
    }

    /** The byte the host already holds for this upload id, so a retry continues instead of restarting. */
    private suspend fun resumePosition(id: String, target: String): Int {
        val answer = call("uploadWorkspaceFile", buildJsonObject {
            put("path", target); put("uploadId", id); put("offset", 0); put("data", ""); put("done", false)
        }, 60_000)
        return answer["resume"]?.jsonPrimitive?.intOrNull ?: 0
    }

    fun download(target: String, name: String) {
        if (!active() || busy) return
        busy = true; error = null
        scope.launch {
            try {
                val info = WireJson.decodeFromJsonElement<WorkspaceFileInfo>(call("workspaceFileInfo", buildJsonObject { put("path", target) }))
                if (workspaceFileTooLarge(info.size)) {
                    error = "A workspace file is at most 100 MiB."
                    return@launch
                }
                val bytes = fetchData(target, info.size, info.sha256)
                val folder = withContext(Dispatchers.IO) { store.attachments.shareFolder() }
                withContext(Dispatchers.IO) {
                    folder.mkdirs()
                    File(folder, name).writeBytes(bytes)
                }
                store.attachments.open(File(folder, name), name)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { busy = false }
        }
    }

    private suspend fun fetchData(target: String, size: Long, sha256: String): ByteArray {
        check(!workspaceFileTooLarge(size)) { "A workspace file is at most 100 MiB." }
        var offset = 0L
        val out = java.io.ByteArrayOutputStream(size.toInt())
        while (offset < size) {
            val chunk = call("downloadWorkspaceFile", buildJsonObject { put("path", target); put("offset", offset) }, 60_000)
            val data = chunk["data"]?.jsonPrimitive?.content?.let { Base64.decode(it, Base64.DEFAULT) }
                ?: throw IllegalStateException("The download was truncated.")
            if (data.isEmpty()) throw IllegalStateException("The download was truncated.")
            check(offset + data.size <= size) { "The download was larger than the file." }
            out.write(data); offset += data.size.toLong()
        }
        val bytes = out.toByteArray()
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
        check(digest == sha256) { "The file failed its integrity check; try the download again." }
        return bytes
    }

    fun rename(target: String, name: String) = prepare("file.rename", buildJsonObject { put("path", target); put("name", name) })
    fun delete(target: String) = prepare("file.delete", buildJsonObject { put("path", target) })

    fun loadSnapshots() {
        if (!active()) return
        loading = true; error = null
        scope.launch {
            try {
                val answer = WireJson.decodeFromJsonElement<WorkspaceSnapshots>(call("workspaceSnapshots", timeoutMillis = 60_000))
                snapshots = answer.snapshots
                retention = answer.retention
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { loading = false }
        }
    }

    /** Saves the retention policy; the host prunes at once and answers the new list. */
    fun saveRetention(keep: Int, days: Int?) {
        if (!active() || busy) return
        busy = true; error = null
        scope.launch {
            try {
                val value = call("setSnapshotRetention", buildJsonObject {
                    put("keep", keep)
                    if (days != null) put("days", days) else put("days", JsonNull)
                }, 120_000)
                val answer = WireJson.decodeFromJsonElement<WorkspaceSnapshots>(value)
                snapshots = answer.snapshots
                retention = answer.retention
                selectedSnapshot = null; diff = null
                notice = "Retention saved"
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { busy = false }
        }
    }

    /** A reviewed cleanup of every archive outside the current policy. */
    fun cleanUpSnapshots() = prepare("snapshot.cleanup", buildJsonObject {})

    fun createSnapshot(label: String) {
        if (!active() || busy) return
        busy = true; error = null
        scope.launch {
            try {
                call("createWorkspaceSnapshot", buildJsonObject { put("label", label) }, 120_000)
                notice = "Snapshot saved"; loadSnapshots()
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { busy = false }
        }
    }

    fun compareSnapshot(id: String) {
        selectedSnapshot = id; diff = null
        scope.launch {
            try { diff = WireJson.decodeFromJsonElement<WorkspaceSnapshotDiff>(call("workspaceSnapshotDiff", buildJsonObject { put("snapshotId", id) }, 120_000)) }
            catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun restoreSnapshot(paths: List<String>) {
        val id = selectedSnapshot ?: return
        prepare("snapshot.restore", buildJsonObject { put("snapshotId", id); put("paths", buildJsonArray { paths.forEach { add(it) } }) })
    }

    fun deleteSnapshot(id: String) = prepare("snapshot.delete", buildJsonObject { put("snapshotId", id) })

    fun loadGit() {
        if (!active()) return
        loading = true; error = null
        scope.launch {
            try {
                val value = WireJson.decodeFromJsonElement<GitPanel>(call("gitPanel", timeoutMillis = 60_000))
                git = value
                gitLog = if (value.repository) WireJson.decodeFromJsonElement<GitLog>(call("gitLog", timeoutMillis = 30_000)).commits else emptyList()
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { loading = false }
        }
    }

    fun showDiff(path: String?) {
        scope.launch {
            try { gitDiff = WireJson.decodeFromJsonElement<GitDiff>(call("gitDiff", buildJsonObject { if (path != null) put("path", path) }, 60_000)) }
            catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun commit(message: String) = prepare("git.commit", buildJsonObject { put("message", message); put("all", true) })
    fun createBranch(name: String) = prepare("git.branch", buildJsonObject { put("name", name) })
    fun checkout(name: String) = prepare("git.checkout", buildJsonObject { put("name", name) })
    fun push() = prepare("git.push", buildJsonObject {})
    fun pullRequest(title: String, body: String, base: String) = prepare("git.pullRequest", buildJsonObject { put("title", title); put("body", body); put("base", base) })

    /** Branches a pull request can target: the host's default first, then what origin has. */
    fun pullRequestBases(panel: GitPanel): List<String> {
        val names = LinkedHashSet(panel.remoteBranches ?: emptyList())
        panel.branches.filter { !it.current }.forEach { names.add(it.name) }
        panel.branch?.let { names.remove(it) }
        val default = panel.defaultBranch
        return (if (default != null && !names.contains(default)) listOf(default) else emptyList()) + names.take(8)
    }

    fun loadTabs() {
        if (!active()) return
        scope.launch {
            try {
                tabs = WireJson.decodeFromJsonElement<TerminalTabs>(call("terminalTabs")).tabs
                if (selectedTab == null) tabs.firstOrNull()?.let { attach(it.id) }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun attach(id: String) {
        selectedTab = id; terminalOutput = ""; terminalSince = 0; matches = emptyList()
        scope.launch {
            try {
                val chunk = WireJson.decodeFromJsonElement<TerminalChunk>(call("reconnectTerminalTab", buildJsonObject { put("tabId", id) }))
                apply(chunk, true)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun pollTerminal() {
        val id = selectedTab ?: return
        if (!active()) return
        scope.launch {
            try {
                val chunk = WireJson.decodeFromJsonElement<TerminalChunk>(call("readTerminalTab", buildJsonObject { put("tabId", id); put("since", terminalSince) }))
                apply(chunk, chunk.reset)
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    private fun apply(chunk: TerminalChunk, reset: Boolean) {
        val text = String(Base64.decode(chunk.data, Base64.DEFAULT))
        terminalOutput = if (reset) text else terminalOutput + text
        if (terminalOutput.length > 512 * 1024) terminalOutput = terminalOutput.takeLast(512 * 1024)
        terminalSince = chunk.offset; terminalAlive = chunk.alive; terminalExit = chunk.exit
    }

    fun searchTerminal(query: String) {
        val id = selectedTab ?: return
        if (query.isBlank()) { matches = emptyList(); return }
        scope.launch {
            try { matches = WireJson.decodeFromJsonElement<TerminalSearch>(call("searchTerminalTab", buildJsonObject { put("tabId", id); put("query", query) })).matches }
            catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
        }
    }

    fun closeTerminal(id: String) = prepare("terminal.close", buildJsonObject { put("tabId", id) })

    /** Replays the whole scrollback for the selected terminal after a dropped stream or a restart. */
    fun reconnectTerminal() {
        val id = selectedTab ?: return
        attach(id)
        notice = "Reconnected"
    }

    fun loadHealth() {
        if (!active()) return
        loading = true; error = null
        scope.launch {
            try { health = WireJson.decodeFromJsonElement<ComputerHealthPanel>(call("computerHealthPanel", timeoutMillis = 120_000)) }
            catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { loading = false }
        }
    }

    private fun prepare(action: String, values: JsonObject) {
        if (!active() || busy) return
        busy = true; error = null
        scope.launch {
            try {
                val body = JsonObject(values + ("action" to JsonPrimitive(action)))
                pending = WireJson.decodeFromJsonElement<WorkspaceApproval>(call("prepareComputerAction", body, 60_000))
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { busy = false }
        }
    }

    fun resolve(approve: Boolean) {
        val target = pending ?: return
        if (!active() || busy) return
        busy = true; error = null
        scope.launch {
            try {
                call("resolveComputerAction", buildJsonObject { put("approvalId", target.approvalId); put("approve", approve) }, 120_000)
                pending = null
                notice = if (approve) "Done" else "Cancelled"
                when {
                    target.kind.startsWith("git.") -> loadGit()
                    target.kind.startsWith("snapshot.") -> loadSnapshots()
                    target.kind == "terminal.close" -> { selectedTab = null; terminalOutput = ""; loadTabs() }
                    else -> load(path)
                }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { fail(failure) }
            finally { busy = false }
        }
    }

    fun cancelApproval() { resolve(false) }

    fun watchTerminals() {
        scope.launch {
            while (active()) { delay(1_200); pollTerminal() }
        }
    }

    private fun join(name: String) = if (path.isEmpty()) name else "$path/$name"
}
