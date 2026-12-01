package com.codync.android

import com.codync.android.core.WireJson
import kotlinx.serialization.decodeFromString
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WorkspaceToolsTest {
    @Test fun aWorkspaceFileBeyondTheLimitIsRefused() {
        assertFalse(workspaceFileTooLarge(WORKSPACE_FILE_LIMIT))
        assertTrue(workspaceFileTooLarge(WORKSPACE_FILE_LIMIT + 1))
    }

    @Test fun listingAndDiffDecodeTheHostShape() {
        val listing = WireJson.decodeFromString<WorkspaceListing>(
            """{"items":[{"name":"src","directory":true,"link":false,"size":0,"modified":5}],"truncated":false}""",
        )
        assertTrue(listing.items.single().directory)
        assertEquals(5L, listing.items.single().modified)

        val diff = WireJson.decodeFromString<WorkspaceSnapshotDiff>(
            """{"snapshotId":"s1","added":[{"path":"new.md","size":4}],"modified":[],"deleted":[{"path":"old.md","size":2}],"files":2,"bytes":6}""",
        )
        assertEquals("new.md", diff.added.single().path)
        assertEquals("old.md", diff.deleted.single().path)
    }

    @Test fun healthKeepsAnUnknownServiceMemoryAsMissing() {
        val health = WireJson.decodeFromString<ComputerHealthPanel>(
            """{"health":{"ramUsedPercent":42,"cpu":7.5,"level":"normal"},"diskTotal":1000,"diskFree":400,
                "services":[{"id":"n8n","name":"n8n","state":"running","pid":12}],
                "disk":{"services":[],"total":0},"largeFiles":[],"ports":{"ports":[],"note":"none"},
                "cleanup":{"candidates":[],"bytes":0}}""",
        )
        assertEquals(42, health.health.ramUsedPercent)
        assertNull(health.services.single().rss)
    }
}
