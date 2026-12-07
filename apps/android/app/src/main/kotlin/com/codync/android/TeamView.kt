package com.codync.android

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import android.text.format.DateUtils
import com.codync.android.core.TeamHandoff
import com.codync.android.core.TeamAuditLine
import com.codync.android.core.TeamBoardFilter
import com.codync.android.core.TeamBoardView
import com.codync.android.core.TeamNode
import com.codync.android.core.TeamOverview
import com.codync.android.core.TeamRole
import com.codync.android.core.TeamTask
import com.codync.android.core.TeamTaskState
import com.codync.android.core.TeamRoleBot
import com.codync.android.design.*
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private enum class TeamTab(val title: String) {
    Room("Control room"), Tasks("Tasks"), Handoffs("Handoffs"), Roles("Roles"), Audit("Audit")
}

/**
 * The team screen: the lead bot's control room, the task board, handoffs, who may do what, and
 * the changes made to all three. Summary and safe actions on the phone, like iOS; the desktop
 * keeps the full graph and editors.
 */
@Composable internal fun TeamView(store: AppStore) {
    var tab by remember { mutableStateOf(TeamTab.Room) }
    var data by remember { mutableStateOf<TeamOverview?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()

    suspend fun refresh() {
        try {
            data = store.teamOverview()
            error = null
        } catch (e: Exception) {
            error = e.message ?: "Couldn't load the team."
        }
    }

    fun act(work: suspend () -> Unit) {
        if (busy) return
        scope.launch {
            busy = true
            try {
                work()
                refresh()
            } catch (e: Exception) {
                error = e.message ?: "Couldn't complete the action."
            } finally {
                busy = false
            }
        }
    }

    LaunchedEffect(store) {
        while (true) {
            refresh()
            delay(8_000)
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Team") {
            if (busy) Spinner() else IconButton(tr("Refresh"), "arrow.clockwise") { scope.launch { refresh() } }
        }
        TabChoice(tab, TeamTab.entries.map { it to tr(it.title) }, { tab = it }, Modifier.padding(horizontal = 20.dp))
        AnimatedVisibility(error != null, enter = fadeIn(Motion.fade()), exit = fadeOut(Motion.fade())) {
            Text(error.orEmpty(), style = Type.footnote, color = Palette.danger,
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp))
        }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())
            .padding(start = 20.dp, end = 20.dp, top = 12.dp, bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(24.dp)) {
            val overview = data
            if (overview == null) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Spinner()
                    Text(tr("Loading the team…"), style = Type.subheadline, color = Palette.secondary)
                }
            } else {
                when (tab) {
                    TeamTab.Room -> TeamRoom(store, overview, busy, { work -> act(work) })
                    TeamTab.Tasks -> TeamTaskBoard(store, overview, busy, { work -> act(work) })
                    TeamTab.Handoffs -> TeamHandoffBoard(store, overview, busy, { work -> act(work) })
                    TeamTab.Roles -> TeamRoleBoard(store, overview, busy, { work -> act(work) })
                    TeamTab.Audit -> TeamAuditBoard(store, overview)
                }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}

@Composable private fun TeamRoom(store: AppStore, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    val summary = data.summary
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
        TeamSummaryCard("Bots", summary.bots, Modifier.weight(1f))
        TeamSummaryCard("Working", summary.working, Modifier.weight(1f))
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
        TeamSummaryCard("Blocked", summary.blocked, Modifier.weight(1f),
            if (summary.blocked > 0) Palette.danger else Palette.text)
        TeamSummaryCard("Tasks open", summary.tasksOpen, Modifier.weight(1f))
    }
    CardSection("Current work", footer = "Summary asks the bot to report in its own chat.") {
        for (node in data.nodes) {
            row { TeamWorkRow(store, node, data, busy, act) }
        }
    }
    CardSection("Blockers", footer = "A blocked card keeps what it waits on.") {
        if (data.blockers.isEmpty()) {
            row { Text(tr("Nothing is blocked."), style = Type.subheadline, color = Palette.tertiary) }
        }
        for (blocker in data.blockers) {
            row {
                Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Symbol(if (blocker.kind == "approval") "hand.raised" else "exclamationmark.triangle", size = 14.dp)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(blocker.title, style = Type.subheadline, color = Palette.text)
                        blocker.detail?.let { Text(it, style = Type.caption, color = Palette.secondary, maxLines = 2) }
                        data.nodes.firstOrNull { it.botId == blocker.botId }?.let {
                            Text(it.name, style = Type.caption, color = Palette.tertiary)
                        }
                    }
                    blocker.taskId?.let { task ->
                        SecondaryButton(tr("Clear"), enabled = !busy,
                            clickLabel = tr("Removes this blocker and lets the card move on.")) {
                            act { storeAction(store, "clearBlocker", taskId = task) }
                        }
                    }
                }
            }
        }
    }
    CardSection("Budgets today") {
        for (node in data.nodes) {
            row {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(node.name, style = Type.subheadline, color = Palette.text, maxLines = 1,
                        overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                    Text(node.budget.limit?.let { "${node.budget.used} / $it" } ?: "${node.budget.used} ${tr("tokens")}",
                        style = Type.caption, color = Palette.secondary)
                }
            }
        }
    }
}

@Composable private fun TeamWorkRow(store: AppStore, node: TeamNode, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Box(Modifier.size(8.dp).clip(RoundedCornerShape(4.dp)).background(statusColor(node.status)))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                Text(node.name, style = Type.subheadline, color = Palette.text)
                if (node.lead) Text(tr("Lead"), style = Type.caption, color = Palette.secondary)
            }
            Text(tr(node.activity.ifEmpty { statusTitle(node.status) }), style = Type.caption, color = Palette.secondary, maxLines = 1)
        }
        if (node.tasks > 0) Text("${node.tasks}", style = Type.caption, color = Palette.tertiary)
        SecondaryButton("Summary", enabled = !busy, clickLabel = tr("Ask ${node.name} for a summary")) {
            act { storeAction(store, "askSummary", botId = node.botId) }
        }
        IconButton(tr("Pause ${node.name}"), "pause.fill", enabled = !busy && node.canPause) {
            act { storeAction(store, "pause", botId = node.botId) }
        }
    }
}

private suspend fun storeAction(store: AppStore, action: String, botId: String? = null, taskId: String? = null) {
    store.teamAction(action, botId, taskId)
}

@Composable private fun TeamSummaryCard(label: String, value: Int, modifier: Modifier = Modifier, tone: Color = Palette.text) {
    Column(modifier.clip(RoundedCornerShape(12.dp)).background(Palette.surface).padding(10.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text("$value", style = Type.title2.semibold, color = tone)
        Text(tr(label), style = Type.caption, color = Palette.secondary)
    }
}

@Composable private fun TeamTaskBoard(store: AppStore, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    var adding by remember { mutableStateOf(false) }
    var title by remember { mutableStateOf("") }
    var owner by remember { mutableStateOf("") }
    var state by remember { mutableStateOf(TeamTaskState.Todo) }
    var link by remember { mutableStateOf("") }
    var views by remember { mutableStateOf<List<TeamBoardView>>(emptyList()) }
    var view by remember { mutableStateOf("") }
    var filter by remember { mutableStateOf(TeamBoardFilter()) }
    var sort by remember { mutableStateOf("updated") }
    var tasks by remember { mutableStateOf<List<TeamTask>>(emptyList()) }
    var naming by remember { mutableStateOf(false) }
    var viewName by remember { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    var error by remember { mutableStateOf<String?>(null) }
    val active = filter.isActive || view.isNotEmpty() || sort != "updated"
    val visible = if (active) tasks else data.tasks

    suspend fun reload() {
        if (!active) {
            tasks = emptyList()
            error = null
            return
        }
        try {
            tasks = store.teamTasks(
                view = view.ifEmpty { null },
                query = filter.query.ifBlank { null },
                owner = filter.owner,
                state = filter.state,
                sort = if (sort == "updated") null else sort,
            )
            error = null
        } catch (e: Exception) {
            error = e.message ?: "Couldn't filter the board."
        }
    }

    LaunchedEffect(store) {
        try { views = store.teamBoardViews() } catch (e: Exception) { error = e.message }
    }
    LaunchedEffect(view, filter, sort) { reload() }

    CardSection("Task board", footer = "Every card keeps its conversation, routine and evidence.",
        accessory = { SecondaryButton(if (adding) "Cancel" else "New task") { adding = !adding } }) {
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                ChoicePicker(view, ["" to tr("All cards")] + views.map { it.id to it.name }, { chosen ->
                    view = chosen
                    val saved = views.firstOrNull { it.id == chosen }
                    filter = saved?.filter ?: TeamBoardFilter()
                    sort = saved?.sort ?: "updated"
                })
                PlainTextField(filter.query, { filter = filter.copy(query = it) },
                    Modifier.weight(1f).pill(Palette.background), "Search cards", singleLine = true)
            }
        }
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                ChoicePicker(filter.owner ?: "", ["" to tr("Any owner")] + data.nodes.map { it.botId to it.name } +
                    listOf("unassigned" to tr("Unassigned")), { filter = filter.copy(owner = it.ifEmpty { null }) })
                ChoicePicker(filter.state ?: "", ["" to tr("Any state")] +
                    TeamTaskState.entries.map { it.wire to tr(it.title) }, { filter = filter.copy(state = it.ifEmpty { null }) })
                ChoicePicker(sort, listOf("updated" to tr("Last touched"), "created" to tr("Newest"),
                    "state" to tr("State"), "title" to tr("Title")), { sort = it })
            }
        }
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                if (naming) {
                    PlainTextField(viewName, { viewName = it }, Modifier.weight(1f).pill(Palette.background), "View name",
                        singleLine = true)
                    PrimaryButton("Save", enabled = viewName.isNotBlank() && !busy) {
                        scope.launch {
                            try {
                                val saved = store.saveTeamBoardView(
                                    views.firstOrNull { it.id == view }?.id, viewName.trim(), filter, sort)
                                views = store.teamBoardViews()
                                view = saved.id
                                naming = false
                                viewName = ""
                            } catch (e: Exception) {
                                error = e.message
                            }
                        }
                    }
                } else {
                    SecondaryButton(if (views.any { it.id == view }) "Save view" else "Save as view") {
                        viewName = views.firstOrNull { it.id == view }?.name ?: ""
                        naming = true
                    }
                    if (view.isNotEmpty()) SecondaryButton("Delete view") {
                        scope.launch {
                            try {
                                store.deleteTeamBoardView(view)
                                views = store.teamBoardViews()
                                view = ""
                            } catch (e: Exception) {
                                error = e.message
                            }
                        }
                    }
                    if (active) SecondaryButton("Reset") {
                        view = ""
                        filter = TeamBoardFilter()
                        sort = "updated"
                    }
                }
            }
        }
        error?.let {
            row { Text(it, style = Type.caption, color = Palette.danger) }
        }
        if (adding) {
            row {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    PlainTextField(title, { title = it }, Modifier.fillMaxWidth().pill(Palette.background), "What needs doing?",
                        singleLine = true)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        ChoicePicker(owner, ["" to tr("Unassigned")] + data.nodes.map { it.botId to it.name }, { owner = it },
                            label = tr("Owner"))
                        ChoicePicker(state, TeamTaskState.entries.map { it to tr(it.title) }, { state = it }, label = tr("State"))
                    }
                    ChoicePicker(link, ["" to tr("No chat")] + data.nodes.map { it.botId to it.name }, { link = it }, label = tr("Chat"))
                    Row {
                        Spacer(Modifier.weight(1f))
                        PrimaryButton("Add", enabled = title.isNotBlank() && !busy,
                            clickLabel = tr("Adds the card to the board.")) {
                            act {
                                storeTeamCreate(store, title.trim(), owner, state, link)
                                title = ""
                                adding = false
                            }
                        }
                    }
                }
            }
        }
        for (column in TeamTaskState.entries) {
            val columnTasks = visible.filter { it.stateValue == column }
            val all = data.tasks.filter { it.stateValue == column }.size
            row {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(tr(column.title), style = Type.subheadline.semibold, color = Palette.text)
                        Text(if (active && columnTasks.size != all) "${columnTasks.size} / $all" else "${columnTasks.size}",
                            style = Type.caption, color = Palette.tertiary)
                    }
                    if (columnTasks.isEmpty()) Text(tr("Nothing here."), style = Type.caption, color = Palette.tertiary)
                    for (task in columnTasks) TeamTaskCard(store, task, data, busy, act)
                }
            }
        }
    }
}

private suspend fun storeTeamCreate(store: AppStore, title: String, owner: String, state: TeamTaskState, link: String) {
    store.createTeamTask(title, botId = owner.takeIf { it.isNotEmpty() }, state = state,
        conversationBotId = link.takeIf { it.isNotEmpty() })
}

@Composable private fun TeamTaskCard(store: AppStore, task: TeamTask, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    var evidence by remember(task.id) { mutableStateOf("") }
    var blocking by remember(task.id) { mutableStateOf(false) }
    var blocker by remember(task.id) { mutableStateOf("") }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Palette.surface).padding(10.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(task.title, style = Type.subheadline.medium, color = Palette.text)
        if (task.detail.isNotEmpty()) Text(task.detail, style = Type.caption, color = Palette.secondary, maxLines = 3)
        task.blocker?.let { Text(it, style = Type.caption, color = Palette.danger) }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            ChoicePicker(task.botId.orEmpty(), ["" to tr("Unassigned")] + data.nodes.map { it.botId to it.name },
                { owner -> act { storeUpdateTask(store, task.id, botId = owner) } }, label = tr("Owner of ${task.title}"))
            ChoicePicker(task.stateValue, TeamTaskState.entries.map { it to tr(it.title) }, { next ->
                if (next == TeamTaskState.Blocked && task.blocker == null) blocking = true
                else act { storeUpdateTask(store, task.id, state = next) }
            }, label = tr("State of ${task.title}"))
        }
        if (blocking) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                PlainTextField(blocker, { blocker = it }, Modifier.weight(1f).pill(Palette.background),
                    "What is it waiting on?", singleLine = true)
                SecondaryButton("Block", enabled = blocker.isNotBlank() && !busy) {
                    act {
                        storeUpdateTask(store, task.id, state = TeamTaskState.Blocked, blocker = blocker.trim())
                        blocking = false
                    }
                }
            }
        }
        if (task.conversation != null || task.routineId != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                task.conversation?.let {
                    Text("💬 ${botName(data, it.botId)}", style = Type.caption, color = Palette.tertiary)
                }
                task.routineId?.let { Text("⏱ $it", style = Type.caption, color = Palette.tertiary) }
            }
        }
        for (item in task.evidence.takeLast(3)) {
            Text(item.text, style = Type.caption, color = Palette.tertiary, maxLines = 2)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            PlainTextField(evidence, { evidence = it }, Modifier.weight(1f).pill(Palette.background), "Leave evidence",
                singleLine = true)
            IconButton(tr("Add evidence"), "plus", enabled = evidence.isNotBlank() && !busy) {
                act {
                    storeUpdateTask(store, task.id, evidence = evidence.trim())
                    evidence = ""
                }
            }
        }
    }
}

private suspend fun storeUpdateTask(
    store: AppStore,
    taskId: String,
    botId: String? = null,
    state: TeamTaskState? = null,
    blocker: String? = null,
    evidence: String? = null,
) {
    store.updateTeamTask(taskId, botId = botId, state = state, blocker = blocker, evidence = evidence)
}

private fun botName(data: TeamOverview, id: String): String =
    data.nodes.firstOrNull { it.botId == id }?.name ?: data.groups.firstOrNull { it.botId == id }?.name ?: id

@Composable private fun TeamHandoffBoard(store: AppStore, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    var adding by remember { mutableStateOf(false) }
    var title by remember { mutableStateOf("") }
    var context by remember { mutableStateOf("") }
    var target by remember { mutableStateOf("") }
    var remoteTarget by remember { mutableStateOf("") }
    var task by remember { mutableStateOf("") }
    var across by remember { mutableStateOf(false) }
    CardSection("Handoffs", footer = "The result comes back to the origin's conversation.",
        accessory = { SecondaryButton(if (adding) "Cancel" else "Hand off") { adding = !adding } }) {
        if (adding) {
            row {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    PlainTextField(title, { title = it }, Modifier.fillMaxWidth().pill(Palette.background),
                        "What is being handed off?", singleLine = true)
                    PlainTextField(context, { context = it }, Modifier.fillMaxWidth().height(88.dp),
                        "Everything the receiving bot needs: goal, files, constraints, what done means.", minLines = 3, maxLines = 6)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        ChoicePicker(target, ["" to tr("Choose by health and load")] + data.nodes.map { it.botId to it.name },
                            { target = it }, label = tr("Receiving bot"))
                        PlainTextField(remoteTarget, { remoteTarget = it }, Modifier.weight(1f).pill(Palette.background),
                            "name@computer", singleLine = true)
                    }
                    ChoicePicker(task, ["" to tr("New card")] +
                        data.tasks.filter { it.stateValue != TeamTaskState.Done }.map { it.id to it.title }, { task = it },
                        label = tr("Task"))
                    if (target.isEmpty() && remoteTarget.isBlank()) {
                        CodyncSwitch(across, { across = it }) { Text(tr("Across computers"), style = Type.subheadline) }
                    }
                    Row {
                        Spacer(Modifier.weight(1f))
                        PrimaryButton("Hand off",
                            enabled = title.isNotBlank() && context.isNotBlank() && !busy,
                            clickLabel = tr("Sends the context package to the receiving bot.")) {
                            act {
                                storeHandoff(store, title.trim(), context.trim(),
                                    target.ifEmpty { remoteTarget.trim() }.takeIf { it.isNotEmpty() },
                                    task.takeIf { it.isNotEmpty() }, across)
                                title = ""
                                context = ""
                                adding = false
                            }
                        }
                    }
                }
            }
        }
        if (data.handoffs.isEmpty()) {
            row { Text(tr("No handoffs yet."), style = Type.subheadline, color = Palette.tertiary) }
        }
        for (handoff in data.handoffs) {
            row { TeamHandoffRow(handoff, data) }
            // A handoff nobody settled can be closed by hand; its card goes back to todo.
            if (handoff.status == "queued" || handoff.status == "running") {
                row {
                    SecondaryButton(tr("Close handoff"), enabled = !busy) {
                        act { store.handoffClose(handoff.id) }
                    }
                }
            }
        }
    }
}

private suspend fun storeHandoff(store: AppStore, title: String, context: String, to: String?, task: String?,
                                 across: Boolean = false) {
    store.handoffTask(title, context, toBotId = to, taskId = task, across = if (to == null && across) true else null)
}

@Composable private fun TeamHandoffRow(handoff: TeamHandoff, data: TeamOverview) {
    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(handoff.title, style = Type.subheadline.medium, color = Palette.text, modifier = Modifier.weight(1f))
            Text(tr(handoff.statusValue.title),
                style = Type.caption2.semibold,
                color = handoffColor(handoff.status),
                modifier = Modifier.clip(RoundedCornerShape(999.dp))
                    .background(handoffColor(handoff.status).copy(alpha = 0.12f)).padding(horizontal = 7.dp, vertical = 1.dp))
        }
        Text("${botName(data, handoff.fromBotId)} → ${botName(data, handoff.toBotId)}" +
            (handoff.computer?.let { " · $it" } ?: ""), style = Type.caption, color = Palette.secondary)
        (handoff.result ?: handoff.error ?: handoff.context.takeIf { it.isNotEmpty() })?.let {
            Text(it, style = Type.caption, color = Palette.tertiary, maxLines = 3)
        }
        handoff.taskId?.let { id ->
            Text("${tr("Task")} · ${data.tasks.firstOrNull { it.id == id }?.title ?: id}",
                style = Type.caption, color = Palette.tertiary)
        }
    }
}

@Composable private fun handoffColor(status: String): Color = when (status) {
    "queued", "running" -> Palette.attention
    "completed" -> Palette.added
    "failed", "cancelled" -> Palette.danger
    else -> Palette.secondary
}

@Composable private fun TeamRoleBoard(store: AppStore, data: TeamOverview, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    CardSection("Who can do what", footer = "Recent changes are also in the Audit tab.") {
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(tr("Role"), style = Type.caption, color = Palette.secondary, modifier = Modifier.width(84.dp))
                Text(tr("Chat"), style = Type.caption, color = Palette.secondary)
                Text(tr("Approve"), style = Type.caption, color = Palette.secondary)
                Text(tr("Rules"), style = Type.caption, color = Palette.secondary)
                Text(tr("Extensions"), style = Type.caption, color = Palette.secondary)
                Text(tr("Artifacts"), style = Type.caption, color = Palette.secondary)
            }
        }
        for (matrix in data.roleMatrix) {
            row {
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(tr(matrix.role.replaceFirstChar { it.uppercase() }), style = Type.caption.medium,
                        color = Palette.text, modifier = Modifier.width(84.dp))
                    mark(matrix.chat)
                    mark(matrix.approve)
                    mark(matrix.changeRules)
                    mark(matrix.installExtensions)
                    mark(matrix.viewArtifacts)
                }
            }
        }
    }
    if (data.audit.isNotEmpty()) {
        CardSection("Recent changes", footer = "Filter every line in the Audit tab.") {
            for (line in data.audit.take(8)) {
                row {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(DateUtils.getRelativeTimeSpanString(line.at).toString(), style = Type.caption,
                            color = Palette.secondary, modifier = Modifier.width(84.dp))
                        Text(tr(line.action), style = Type.caption, color = Palette.text, modifier = Modifier.weight(1f))
                        Text(line.detail, style = Type.caption, color = Palette.tertiary, maxLines = 1)
                    }
                }
            }
        }
    }
    for (bot in data.roles) {
        RoleBotCard(store, bot, busy, act)
    }
}

@Composable private fun RoleBotCard(store: AppStore, bot: TeamRoleBot, busy: Boolean, act: (suspend () -> Unit) -> Unit) {
    val devices = bot.roles.filter { it.actor != "local" }
    var selecting by remember(bot.botId) { mutableStateOf(false) }
    var selected by remember(bot.botId) { mutableStateOf(setOf<String>()) }
    var preset by remember(bot.botId) { mutableStateOf(TeamRole.Reader) }
    CardSection(bot.name, footer = if (devices.size == 1) "Pair a phone to give someone else a role." else null,
        accessory = {
            if (devices.size > 1) {
                SecondaryButton(if (selecting) "Done" else "Apply in batch",
                    clickLabel = tr("Chooses several devices to give the same role.")) { selecting = !selecting }
            }
        }) {
        if (selecting) {
            row {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (actor in devices) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.fillMaxWidth().clickable(onClickLabel = tr("Select ${actor.name}")) {
                                selected = if (actor.actor in selected) selected - actor.actor else selected + actor.actor
                            }) {
                            Symbol(if (actor.actor in selected) "checkmark.square.fill" else "square", size = 16.dp)
                            Text(actor.name, style = Type.subheadline, color = Palette.text)
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        ChoicePicker(preset, TeamRole.entries.map { it to tr(it.title) }, { preset = it },
                            label = tr("Role"))
                        SecondaryButton("Apply to ${selected.size}", enabled = selected.isNotEmpty() && !busy,
                            clickLabel = tr("Gives every selected device this role.")) {
                            val actors = selected.sorted()
                            act { store.setTeamRoles(bot.botId, actors.map { it to preset.wire }) }
                            selected = emptySet()
                            selecting = false
                        }
                    }
                    Text(tr("A preset gives every selected device the same role; it is the same owner-only decision as one change."),
                        style = Type.caption, color = Palette.tertiary)
                }
            }
        }
        for (actor in bot.roles) {
            row {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (selecting && actor.actor != "local") {
                        Symbol(if (actor.actor in selected) "checkmark.square.fill" else "square", size = 16.dp)
                    }
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                            Text(actor.name, style = Type.subheadline, color = Palette.text)
                            if (actor.you) Text(tr("You"), style = Type.caption, color = Palette.secondary)
                            if (!actor.assigned) Text(tr("default"), style = Type.caption, color = Palette.tertiary)
                        }
                        Text(actor.platform, style = Type.caption, color = Palette.tertiary)
                    }
                    if (actor.actor == "local") {
                        Text(tr("Owner"), style = Type.subheadline, color = Palette.secondary)
                    } else {
                        val role = TeamRole.entries.firstOrNull { it.wire == actor.role } ?: TeamRole.Owner
                        ChoicePicker(role, TeamRole.entries.map { it to tr(it.title) }, { next ->
                            act { store.setTeamRole(bot.botId, actor.actor, next.wire) }
                        }, enabled = !busy, label = tr("Role of ${actor.name} on ${bot.name}"))
                    }
                }
            }
        }
    }
}

@Composable private fun TeamAuditBoard(store: AppStore, data: TeamOverview) {
    var kind by remember { mutableStateOf("") }
    var bot by remember { mutableStateOf("") }
    var lines by remember { mutableStateOf<List<TeamAuditLine>>(data.audit.take(30)) }
    var total by remember { mutableStateOf(data.audit.size) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(kind, bot) {
        if (kind.isEmpty() && bot.isEmpty()) {
            lines = data.audit.take(30)
            total = data.audit.size
            error = null
            return@LaunchedEffect
        }
        try {
            lines = store.teamAudit(kind = kind.ifEmpty { null }, botId = bot.ifEmpty { null }, limit = 100)
            total = lines.size
            error = null
        } catch (e: Exception) {
            error = e.message
        }
    }
    CardSection("Team audit", footer = "Pairing, revoked access and other security lines stay in Settings → Audit log.") {
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                ChoicePicker(kind, listOf("" to tr("Everything"), "roles" to tr("Roles"), "cards" to tr("Cards"),
                    "handoffs" to tr("Handoffs"), "interventions" to tr("Interventions")), { kind = it })
                ChoicePicker(bot, listOf("" to tr("Anyone")) + data.nodes.map { it.botId to it.name }, { bot = it })
                Spacer(Modifier.weight(1f))
                Text("${lines.size} / $total", style = Type.caption, color = Palette.tertiary)
            }
        }
        error?.let {
            row { Text(it, style = Type.caption, color = Palette.danger) }
        }
        if (lines.isEmpty()) {
            row { Text(tr("No team changes match this filter."), style = Type.subheadline, color = Palette.tertiary) }
        }
        for (line in lines) {
            row {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(DateUtils.getRelativeTimeSpanString(line.at).toString(), style = Type.caption,
                        color = Palette.secondary, modifier = Modifier.width(84.dp))
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text(tr(line.action), style = Type.caption, color = Palette.text)
                        Text(line.detail, style = Type.caption2, color = Palette.tertiary, maxLines = 1)
                    }
                    Text(if (line.by == null || line.by == "local") tr("This computer") else line.by ?: "",
                        style = Type.caption2, color = Palette.tertiary, maxLines = 1)
                }
            }
        }
    }
}

@Composable private fun mark(on: Boolean) {
    Text(if (on) "✓" else "—", style = Type.caption,
        color = if (on) Palette.text else Palette.tertiary,
        modifier = Modifier.width(22.dp))
}

@Composable private fun statusColor(status: String): Color = when (status) {
    "working" -> Palette.accent
    "needsInput" -> Palette.warning
    "error" -> Palette.danger
    else -> Palette.tertiary
}

private fun statusTitle(status: String): String = when (status) {
    "working" -> "Working"
    "needsInput" -> "Needs you"
    "error" -> "Error"
    else -> "Idle"
}




