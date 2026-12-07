package com.codync.android

import com.codync.android.core.TeamHandoff
import com.codync.android.core.TeamOverview
import com.codync.android.core.TeamTask
import com.codync.android.core.TeamTaskState
import com.codync.android.core.WireJson
import kotlinx.serialization.Serializable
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
): TeamHandoff {
    val answer = WireJson.decodeFromJsonElement<HandoffAnswer>(hostQuery("handoffTask", buildJsonObject {
        put("title", title)
        put("context", context)
        if (toBotId != null) put("toBotId", toBotId)
        if (taskId != null) put("taskId", taskId)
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

@Serializable private data class TaskAnswer(val task: TeamTask)
@Serializable private data class HandoffAnswer(val handoff: TeamHandoff)
