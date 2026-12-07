package com.codync.android

import com.codync.android.core.TeamAuditLine
import com.codync.android.core.TeamBoardFilter
import com.codync.android.core.TeamBoardView
import com.codync.android.core.TeamHandoff
import com.codync.android.core.TeamOverview
import com.codync.android.core.TeamTask
import com.codync.android.core.TeamTaskState
import com.codync.android.core.WireJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** The team surface's host calls (host `teams`). */
internal suspend fun AppStore.teamOverview(): TeamOverview =
    WireJson.decodeFromJsonElement(hostQuery("teamOverview", buildJsonObject {}))

internal suspend fun AppStore.setTeamRole(botId: String, actor: String, role: String) {
    hostQuery("setTeamRole", buildJsonObject {
        put("botId", botId)
        put("actor", actor)
        put("role", role)
    })
}

/** Gives several devices one role preset (or clears them) in one call. */
internal suspend fun AppStore.setTeamRoles(botId: String, assignments: List<Pair<String, String>>) {
    hostQuery("setTeamRoles", buildJsonObject {
        put("botId", botId)
        put("assignments", buildJsonArray {
            for ((actor, role) in assignments) {
                add(buildJsonObject {
                    put("actor", actor)
                    put("role", role)
                })
            }
        })
    }, timeoutMillis = 30_000)
}

/** Applies one preset to every paired device. */
internal suspend fun AppStore.applyTeamRolePreset(botId: String, preset: String) {
    hostQuery("setTeamRoles", buildJsonObject {
        put("botId", botId)
        put("preset", preset)
    }, timeoutMillis = 30_000)
}

internal suspend fun AppStore.createTeamTask(
    title: String,
    detail: String = "",
    botId: String? = null,
    state: TeamTaskState = TeamTaskState.Todo,
    conversationBotId: String? = null,
): TeamTask {
    val answer = WireJson.decodeFromJsonElement<TaskAnswer>(hostQuery("createTeamTask", buildJsonObject {
        put("title", title)
        put("detail", detail)
        put("state", state.wire)
        if (botId != null) put("botId", botId)
        if (conversationBotId != null) put("conversation", buildJsonObject { put("botId", conversationBotId) })
    }))
    return answer.task
}

internal suspend fun AppStore.updateTeamTask(
    taskId: String,
    title: String? = null,
    detail: String? = null,
    botId: String? = null,
    state: TeamTaskState? = null,
    blocker: String? = null,
    evidence: String? = null,
): TeamTask {
    val answer = WireJson.decodeFromJsonElement<TaskAnswer>(hostQuery("updateTeamTask", buildJsonObject {
        put("taskId", taskId)
        if (title != null) put("title", title)
        if (detail != null) put("detail", detail)
        if (botId != null) put("botId", botId)
        if (state != null) put("state", state.wire)
        if (blocker != null) put("blocker", blocker)
        if (evidence != null) put("evidence", evidence)
    }))
    return answer.task
}

internal suspend fun AppStore.handoffTask(
    title: String,
    context: String,
    toBotId: String? = null,
    taskId: String? = null,
    across: Boolean? = null,
): TeamHandoff {
    val answer = WireJson.decodeFromJsonElement<HandoffAnswer>(hostQuery("handoffTask", buildJsonObject {
        put("title", title)
        put("context", context)
        if (toBotId != null) put("toBotId", toBotId)
        if (taskId != null) put("taskId", taskId)
        if (across != null) put("across", across)
    }, timeoutMillis = 45_000))
    return answer.handoff
}

internal suspend fun AppStore.teamAction(
    action: String,
    botId: String? = null,
    taskId: String? = null,
): TeamOverview = WireJson.decodeFromJsonElement(hostQuery("teamAction", buildJsonObject {
    put("action", action)
    if (botId != null) put("botId", botId)
    if (taskId != null) put("taskId", taskId)
}))

/** Closes a handoff by hand (`cancelled` moves its card back to todo); the new room comes back. */
internal suspend fun AppStore.handoffClose(handoffId: String, status: String = "cancelled"): TeamOverview =
    WireJson.decodeFromJsonElement(hostQuery("handoffClose", buildJsonObject {
        put("handoffId", handoffId)
        put("status", status)
    }))

/** The team's recent changes, filtered by kind, bot or who did it. */
internal suspend fun AppStore.teamAudit(
    kind: String? = null,
    botId: String? = null,
    by: String? = null,
    limit: Int? = null,
): List<TeamAuditLine> {
    val answer = WireJson.decodeFromJsonElement<AuditAnswer>(hostQuery("teamAudit", buildJsonObject {
        if (kind != null) put("kind", kind)
        if (botId != null) put("botId", botId)
        if (by != null) put("by", by)
        if (limit != null) put("limit", limit)
    }, timeoutMillis = 30_000))
    return answer.lines
}

internal suspend fun AppStore.teamBoardViews(): List<TeamBoardView> =
    WireJson.decodeFromJsonElement<ViewsAnswer>(hostQuery("teamBoardViews", buildJsonObject {}))
        .views

internal suspend fun AppStore.saveTeamBoardView(
    id: String?,
    name: String,
    filter: TeamBoardFilter,
    sort: String,
    descending: Boolean? = null,
): TeamBoardView {
    val answer = WireJson.decodeFromJsonElement<ViewAnswer>(hostQuery("saveTeamBoardView", buildJsonObject {
        if (id != null) put("id", id)
        put("name", name)
        put("filter", buildJsonObject {
            put("query", filter.query)
            filter.owner?.let { put("owner", it) }
            filter.state?.let { put("state", it) }
        })
        put("sort", sort)
        if (descending != null) put("descending", descending)
    }, timeoutMillis = 30_000))
    return answer.view
}

internal suspend fun AppStore.deleteTeamBoardView(id: String) {
    hostQuery("deleteTeamBoardView", buildJsonObject { put("id", id) }, timeoutMillis = 30_000)
}

/** The board as a view, search, owner or order arranges it. */
internal suspend fun AppStore.teamTasks(
    view: String? = null,
    query: String? = null,
    owner: String? = null,
    state: String? = null,
    sort: String? = null,
): List<TeamTask> {
    val answer = WireJson.decodeFromJsonElement<TasksAnswer>(hostQuery("teamTasks", buildJsonObject {
        if (view != null) put("view", view)
        if (query != null) put("query", query)
        if (owner != null) put("owner", owner)
        if (state != null) put("state", state)
        if (sort != null) put("sort", sort)
    }, timeoutMillis = 30_000))
    return answer.tasks
}

@Serializable private data class TaskAnswer(val task: TeamTask)
@Serializable private data class HandoffAnswer(val handoff: TeamHandoff)
@Serializable private data class TasksAnswer(val tasks: List<TeamTask> = emptyList())
@Serializable private data class AuditAnswer(val lines: List<TeamAuditLine> = emptyList(), val total: Int = 0)
@Serializable private data class ViewsAnswer(val views: List<TeamBoardView> = emptyList())
@Serializable private data class ViewAnswer(val view: TeamBoardView)
