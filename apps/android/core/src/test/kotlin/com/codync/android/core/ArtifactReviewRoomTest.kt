package com.codync.android.core

import org.junit.Assert.*
import org.junit.Test

class ArtifactReviewRoomTest {
    private val artifact = """{"id":"a","botId":"b","title":"Landing","size":1,"sha256":"x","createdAt":1,"updatedAt":5,"approval":"changes_requested"}"""

    @Test fun `room decodes the comparison and the answered comments`() {
        val room = ArtifactReviewRoom.decode(WireJson.parseToJsonElement("""{"artifact":$artifact,
            "versions":[{"at":2,"size":10,"title":"Landing"}],
            "compare":{"at":2,"addedCount":1,"removedCount":2,"added":["New"],"removed":["Old","Gone"],"identical":false},
            "comments":[{"id":"c","selector":"#hero","text":"Bigger","at":3,"addressed":true}],"openComments":0}"""))
        assertEquals(ArtifactApproval.ChangesRequested, room.artifact.approval)
        assertEquals("+1 −2 lines", room.summary)
        assertTrue(room.comments.single().addressed)
        assertEquals(2L, room.versions.single().at)
    }

    @Test fun `room without an earlier version says so`() {
        val room = ArtifactReviewRoom.decode(WireJson.parseToJsonElement("""{"artifact":$artifact,"versions":[],"compare":null,"comments":[],"openComments":0}"""))
        assertNull(room.compare)
        assertEquals("No earlier version to compare with.", room.summary)
    }
}
