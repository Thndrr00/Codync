package com.codync.android.core

import kotlinx.serialization.decodeFromString
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TeamTest {
    private val overview = """
        {
          "summary": {"bots": 2, "working": 1, "blocked": 1, "tasksOpen": 1, "handoffsActive": 1},
          "nodes": [
            {"botId": "lead", "name": "Lead", "lead": true, "status": "working", "activity": "Reviewing",
             "tasks": 0, "budget": {"used": 10, "limit": 100, "level": "normal"}, "canPause": true,
             "canAskSummary": true}
          ],
          "links": [{"from": "lead", "to": "builder", "kind": "handoff", "status": "running"}],
          "blockers": [{"kind": "task", "botId": "builder", "taskId": "t1", "title": "Waiting",
                        "detail": "API key", "since": 5}],
          "tasks": [
            {"id": "t1", "title": "Ship", "botId": "builder", "state": "doing", "createdBy": "local",
             "createdAt": 1, "updatedAt": 2, "conversation": {"botId": "builder", "entryId": "e1"},
             "evidence": [{"at": 2, "by": "builder", "text": "opened the PR"}]}
          ],
          "handoffs": [
            {"id": "h1", "taskId": "t1", "fromBotId": "lead", "toBotId": "builder", "title": "Ship",
             "context": "The context", "status": "running", "requestId": "r1", "createdAt": 1, "updatedAt": 2}
          ],
          "roles": [
            {"botId": "builder", "name": "Builder", "roles": [
              {"actor": "local", "name": "This computer", "platform": "local", "role": "owner",
               "you": true, "assigned": false,
               "powers": {"chat": true, "approve": true, "changeRules": true, "installExtensions": true,
                          "viewArtifacts": true}}]}
          ],
          "roleMatrix": [
            {"role": "reader", "chat": false, "approve": false, "changeRules": false,
             "installExtensions": false, "viewArtifacts": true}
          ],
          "audit": [{"at": 3, "action": "A bot's role changed", "detail": "builder phone reader"}],
          "controls": [{"id": "pause", "label": "Pause", "icon": "pause.fill", "detail": "Stop", "needs": "bot"}]
        }
    """.trimIndent()

    @Test fun `the team overview decodes cards, handoffs and roles`() {
        val data = WireJson.decodeFromString<TeamOverview>(overview)
        assertEquals(1, data.summary.working)
        assertTrue(data.nodes.single().lead)
        assertEquals(100L, data.nodes.single().budget.limit ?: 0L)
        assertEquals("handoff", data.links.single().kind)
        assertEquals("t1", data.blockers.single().taskId)
        assertEquals(TeamTaskState.Doing, data.tasks.single().stateValue)
        assertEquals("e1", data.tasks.single().conversation?.entryId)
        assertEquals("opened the PR", data.tasks.single().evidence.single().text)
        assertEquals(TeamHandoffStatus.Running, data.handoffs.single().statusValue)
        assertTrue(data.roles.single().roles.single().powers?.installExtensions == true)
        assertTrue(data.roleMatrix.single().viewArtifacts)
        assertEquals("builder phone reader", data.audit.single().detail)
    }

    @Test fun `an unknown task state or handoff status reads as the first state`() {
        val changed = overview.replace("\"state\": \"doing\"", "\"state\": \"later\"")
            .replace("\"status\": \"running\"", "\"status\": \"away\"")
        val data = WireJson.decodeFromString<TeamOverview>(changed)
        assertEquals(TeamTaskState.Todo, data.tasks.single().stateValue)
        assertEquals(TeamHandoffStatus.Queued, data.handoffs.single().statusValue)
    }

    @Test fun `roles keep the host's wire names and a remote owner has no name`() {
        assertEquals("operator", TeamRole.Operator.wire)
        assertEquals("Blocked", TeamTaskState.Blocked.title)
        assertEquals("Stopped", TeamHandoffStatus.Cancelled.title)
        assertNull(TeamTask(id = "t", title = "Task").botId)
    }

    @Test fun `an audit line keeps who changed it and the host's kind`() {
        val line = WireJson.decodeFromString<TeamAuditLine>(
            """{"at": 3, "action": "A bot's role changed", "detail": "builder phone reader", "by": "phone", "kind": "roles"}""",
        )
        assertEquals("phone", line.by)
        assertEquals("roles", line.kind)
        // A line from before callers were recorded decodes with no author, never an error.
        val old = WireJson.decodeFromString<TeamAuditLine>(
            """{"at": 1, "action": "A bot's role changed", "detail": "builder phone reader"}""",
        )
        assertNull(old.by)
        assertNull(old.kind)
    }

    @Test fun `a board filter is active only when it narrows the board`() {
        assertTrue(!TeamBoardFilter().isActive)
        assertTrue(!TeamBoardFilter(query = "   ").isActive)
        assertTrue(TeamBoardFilter(query = "login").isActive)
        assertTrue(TeamBoardFilter(owner = "builder").isActive)
        assertTrue(TeamBoardFilter(state = "blocked").isActive)
    }

    @Test fun `a saved view round trips its filter order and direction`() {
        val view = WireJson.decodeFromString<TeamBoardView>(
            """{"id": "v1", "name": "Mine", "filter": {"query": "docs", "owner": "builder", "state": "todo"},
               "sort": "title", "createdAt": 1, "updatedAt": 2}""",
        )
        assertEquals("builder", view.filter.owner)
        assertEquals("title", view.sort)
        assertNull(view.descending)
        val reversed = WireJson.decodeFromString<TeamBoardView>(
            """{"id": "v2", "name": "Old", "filter": {}, "sort": "created", "descending": false, "createdAt": 1, "updatedAt": 2}""",
        )
        assertEquals(false, reversed.descending)
    }
}
