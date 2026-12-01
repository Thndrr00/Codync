package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PushDigestTest {

    @Test fun aDigestDecodesItsLinesAndKeepsNoReplyTarget() {
        val alert = PushAlert.decode(
            """{"title":"2 updates","body":"Builder: tests passed","digest":[
                {"botId":"b1","botName":"Builder","kind":"done","title":"Tests","body":"Passed","at":4}
            ]}""",
        )
        assertEquals(1, alert.digest.size)
        assertEquals("Builder", alert.digest.first().botName)
        assertNull(alert.approval)
        assertTrue(alert.digest.first().body == "Passed")
    }

    @Test fun aSummaryOnlyOffersOpeningTheBotList() {
        val digest = PushAlert("2 updates", body = "Builder: tests passed", digest = listOf(PushDigestItem(botId = "b1", botName = "Builder")))
        assertEquals(listOf<PushAction>(PushAction.OpenSummary), digest.actions("done"))
        // Even an alert that also carried an approval never turns a summary into a reply to one bot.
        val withApproval = digest.copy(approval = PushApproval("entry", listOf(PushOption("allow_once", "Allow"))))
        assertEquals(listOf<PushAction>(PushAction.OpenSummary), withApproval.actions("needsInput"))
    }

    @Test fun anInputRequestOffersItsOwnOptionsAndOtherAlertsOpenTheConversation() {
        val approval = PushAlert("Reviewer", body = "Choose", approval = PushApproval("entry",
            listOf(PushOption("allow_once", "Allow"), PushOption("reject_once", "Reject"))))
        assertEquals(listOf<PushAction>(PushAction.Approve(PushOption("allow_once", "Allow")),
            PushAction.Approve(PushOption("reject_once", "Reject"))), approval.actions("needsInputApproval"))
        assertEquals(listOf<PushAction>(PushAction.Reply), PushAlert("Reviewer", body = "Choose").actions("needsInput"))
        assertEquals(listOf<PushAction>(PushAction.OpenConversation), PushAlert("Reviewer", body = "Done").actions("done"))
        assertEquals(listOf<PushAction>(PushAction.OpenConversation), PushAlert("Reviewer", body = "Old host").actions(null))
    }

    @Test fun anAlwaysAllowApprovalHasNoInlineAction() {
        val approval = PushAlert("Reviewer", body = "Choose", approval = PushApproval("entry",
            listOf(PushOption("allow_always", "Always"), PushOption("reject_always", "Never"))))
        assertEquals(emptyList<PushAction>(), approval.actions("needsInputApproval"))
    }
}
