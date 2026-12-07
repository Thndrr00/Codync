package com.codync.android.core

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AttentionAndBranchTest {
    private val json = Json { ignoreUnknownKeys = true }

    @Test fun attentionDecodesReviewActions() {
        val item = json.decodeFromString<AttentionItem>(
            """{"key":"review:bot:a1","kind":"review","botId":"bot","botName":"Critic","title":"Artifact waiting for review","detail":"Report","since":1200,"actions":["approve","reject","snooze"]}"""
        )
        assertEquals(AttentionKind.Review, item.kind)
        assertEquals(listOf(AttentionAction.Approve, AttentionAction.Reject, AttentionAction.Snooze), item.actions)
    }

    @Test fun branchThreadAndStateAreVisibleToClients() {
        val branch = json.decodeFromString<Branch>(
            """{"id":"b1","botId":"bot","name":"Parser","color":"blue","state":"working","parentSeq":0,"parentText":"Rewrite it"}"""
        )
        assertEquals("branch:b1", branch.threadId)
        assertTrue(branch.isOpen)
        assertEquals("Working", branch.stateTitle)
    }

    @Test fun outlineDurationUsesHoursOnlyWhenNeeded() {
        assertEquals("0:00", outlineDuration(0))
        assertEquals("1:05", outlineDuration(65_000))
        assertEquals("1:02:03", outlineDuration(3_723_000))
    }

    @Test fun outlineSearchReadsTitlesToolsArtifactsAndErrors() {
        val tools = OutlineTurn(turn = 1, title = "Build", tools = listOf(OutlineTool(kind = "execute", title = "make report")))
        val artifacts = OutlineTurn(turn = 2, title = "Design", artifacts = listOf(OutlineArtifact(id = "a", title = "Pricing")))
        val errors = OutlineTurn(turn = 3, title = "Fix", errors = listOf("Tool failed: edit"))
        assertTrue(outlineMatches(tools, "MAKE REPORT"))
        assertTrue(outlineMatches(artifacts, "pricing"))
        assertTrue(outlineMatches(errors, "failed"))
        assertTrue(outlineMatches(errors, "   "), "an empty search keeps every turn")
        assertTrue(!outlineMatches(errors, "refactor"))
    }
}
