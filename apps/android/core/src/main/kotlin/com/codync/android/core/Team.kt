package com.codync.android.core

import kotlinx.serialization.Serializable

// The team surface (host `teams`): roles, tasks, handoffs and the control room. Wire names match
// the host's JSON; the optional fields are those a host before the feature doesn't send.

@Serializable
data class TeamPowers(
    val chat: Boolean = false,
    val approve: Boolean = false,
    val changeRules: Boolean = false,
    val installExtensions: Boolean = false,
    val viewArtifacts: Boolean = false,
)

@Serializable
data class TeamMatrixRow(
    val role: String,
    val chat: Boolean = false,
    val approve: Boolean = false,
    val changeRules: Boolean = false,
    val installExtensions: Boolean = false,
    val viewArtifacts: Boolean = false,
)

@Serializable
data class TeamRoleRow(
    val actor: String,
    val name: String,
    val platform: String,
    val role: String,
    val you: Boolean = false,
    val assigned: Boolean = false,
    val powers: TeamPowers? = null,
)

@Serializable
data class TeamRoleBot(
    val botId: String,
    val name: String,
    val kind: String = "bot",
    val roles: List<TeamRoleRow> = emptyList(),
    val matrix: List<TeamMatrixRow> = emptyList(),
)

@Serializable
data class TeamSummary(
    val bots: Int = 0,
    val groups: Int = 0,
    val working: Int = 0,
    val needsInput: Int = 0,
    val blocked: Int = 0,
    val tasksOpen: Int = 0,
    val handoffsActive: Int = 0,
)

@Serializable
data class TeamBudget(
    val used: Long = 0,
    val limit: Long? = null,
    val level: String? = null,
)

@Serializable
data class TeamNode(
    val botId: String,
    val name: String,
    val kind: String = "bot",
    val lead: Boolean = false,
    val hidden: Boolean = false,
    val backend: String = "",
    val model: String? = null,
    val status: String = "idle",
    val activity: String = "",
    val startedAt: Long? = null,
    val tasks: Int = 0,
    val budget: TeamBudget = TeamBudget(),
    val canPause: Boolean = false,
    val canAskSummary: Boolean = true,
)

@Serializable
data class TeamGroup(
    val botId: String,
    val name: String,
    val members: List<String> = emptyList(),
    val status: String = "idle",
)

@Serializable
data class TeamLink(
    val from: String,
    val to: String,
    val kind: String,
    val status: String? = null,
)

@Serializable
data class TeamBlocker(
    val kind: String,
    val botId: String? = null,
    val taskId: String? = null,
    val routineId: String? = null,
    val title: String,
    val detail: String? = null,
    val since: Long? = null,
)

@Serializable
data class TeamEvidence(
    val at: Long,
    val by: String,
    val text: String,
)

@Serializable
data class TeamTaskLink(
    val botId: String,
    val entryId: String? = null,
)

@Serializable
data class TeamTask(
    val id: String,
    val title: String,
    val detail: String = "",
    val botId: String? = null,
    val state: String = "todo",
    val blocker: String? = null,
    val conversation: TeamTaskLink? = null,
    val routineId: String? = null,
    val createdBy: String = "",
    val createdAt: Long = 0,
    val updatedAt: Long = 0,
    val evidence: List<TeamEvidence> = emptyList(),
) {
    val stateValue: TeamTaskState get() = TeamTaskState.entries.firstOrNull { it.wire == state } ?: TeamTaskState.Todo
}

@Serializable
data class TeamHandoff(
    val id: String,
    val taskId: String? = null,
    val fromBotId: String,
    val toBotId: String,
    val title: String,
    val context: String = "",
    val status: String = "queued",
    val requestId: String = "",
    val result: String? = null,
    val error: String? = null,
    val computer: String? = null,
    val createdAt: Long = 0,
    val updatedAt: Long = 0,
) {
    val statusValue: TeamHandoffStatus get() = TeamHandoffStatus.entries.firstOrNull { it.wire == status } ?: TeamHandoffStatus.Queued
}

@Serializable
data class TeamControl(
    val id: String,
    val label: String,
    val icon: String = "",
    val detail: String = "",
    val needs: String = "bot",
)

@Serializable
data class TeamUsageRow(
    val id: String,
    val name: String,
    val percent: Double = 0.0,
    val source: String = "",
    val updatedAt: Long = 0,
)

@Serializable
data class TeamAuditLine(
    val at: Long = 0,
    val action: String,
    val detail: String = "",
    /** The device key that made the change; `local` for this computer, null in older lines. */
    val by: String? = null,
    /** `roles`, `cards`, `handoffs` or `interventions`, as the host classifies the line. */
    val kind: String? = null,
)

@Serializable
data class TeamRolePreset(
    val role: String,
    val label: String = "",
    val summary: String = "",
    val powers: TeamPowers = TeamPowers(),
)

@Serializable
data class TeamBoardFilter(
    val query: String = "",
    val owner: String? = null,
    val state: String? = null,
) {
    val isActive: Boolean get() = query.isNotBlank() || owner != null || state != null
}

@Serializable
data class TeamBoardView(
    val id: String,
    val name: String,
    val filter: TeamBoardFilter = TeamBoardFilter(),
    val sort: String = "updated",
    val descending: Boolean? = null,
    val createdAt: Long = 0,
    val updatedAt: Long = 0,
)

@Serializable
data class TeamBoardSortOption(
    val id: String,
    val descending: Boolean = false,
)

@Serializable
data class TeamOverview(
    val summary: TeamSummary = TeamSummary(),
    val nodes: List<TeamNode> = emptyList(),
    val groups: List<TeamGroup> = emptyList(),
    val links: List<TeamLink> = emptyList(),
    val blockers: List<TeamBlocker> = emptyList(),
    val tasks: List<TeamTask> = emptyList(),
    val handoffs: List<TeamHandoff> = emptyList(),
    val roles: List<TeamRoleBot> = emptyList(),
    val roleMatrix: List<TeamMatrixRow> = emptyList(),
    val rolePresets: List<TeamRolePreset> = emptyList(),
    val audit: List<TeamAuditLine> = emptyList(),
    val controls: List<TeamControl> = emptyList(),
    val usage: List<TeamUsageRow> = emptyList(),
)

enum class TeamTaskState(val wire: String, val title: String) {
    Todo("todo", "To do"),
    Doing("doing", "Doing"),
    Blocked("blocked", "Blocked"),
    Done("done", "Done"),
}

enum class TeamHandoffStatus(val wire: String, val title: String) {
    Queued("queued", "Queued"),
    Running("running", "Running"),
    Completed("completed", "Completed"),
    Failed("failed", "Failed"),
    Cancelled("cancelled", "Stopped"),
}

enum class TeamRole(val wire: String, val title: String) {
    Owner("owner", "Owner"),
    Editor("editor", "Editor"),
    Operator("operator", "Operator"),
    Reader("reader", "Reader"),
}
