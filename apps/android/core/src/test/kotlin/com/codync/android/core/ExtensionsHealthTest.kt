package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ExtensionsHealthTest {
    @Test fun `connector health decodes tools failure and auth`() {
        val overview = WireJson.decodeFromJsonElement<ConnectorHealthOverview>(
            WireJson.parseToJsonElement(
                """
                {"items":[{
                  "id":"gh","name":"GitHub","description":"Repos","kind":"local","auth":"signedIn",
                  "url":null,"keys":["TOKEN"],"enabled":true,
                  "bots":[{"id":"b1","name":"One"}],
                  "tools":[{"tool":"list_repos","mode":"allow","explicit":false}],
                  "toolCount":1,
                  "lastFailure":{"kind":"tool","message":"boom","at":1700000000000},
                  "lastTest":{"at":1700000000000,"ok":true,"status":"ready","toolCount":1}
                }]}
                """,
            ),
        )
        assertEquals(1, overview.items.size)
        assertEquals("Signed in", overview.items[0].authLabel)
        assertEquals("list_repos", overview.items[0].tools.first().tool)
        assertTrue(overview.items[0].failureLine?.contains("boom") == true)
    }

    @Test fun `credential references never carry a value`() {
        val vault = WireJson.decodeFromJsonElement<CredentialVault>(
            WireJson.parseToJsonElement(
                """
                {"items":[{
                  "id":"vault:linear.key","label":"API key","service":"linear","serviceName":"Linear",
                  "kind":"secret","slot":"linear.key","updatedAt":1700000000000,"fingerprint":"abc",
                  "rotatable":true,"requiresValue":true,"testable":true
                }],"count":1}
                """,
            ),
        )
        assertEquals("Linear", vault.items[0].serviceName)
        assertTrue(vault.items[0].requiresValue)
    }

    @Test fun `a plugin review decodes permissions files and diff`() {
        val review = WireJson.decodeFromJsonElement<PluginReview>(
            WireJson.parseToJsonElement(
                """
                {"id":"od-logo","version":"1.2.0","title":"Logo","description":"Draws","kind":"skill",
                 "capabilities":["prompt:inject"],"fileCount":2,"approved":false,
                 "permissions":{"capabilities":["prompt:inject"],"actions":["Copies skills"],"files":"Reads only"},
                 "files":[{"path":"skill/SKILL.md","size":12,"sha256":"abc"}],
                 "diff":{"files":{"added":["a"],"removed":[],"changed":["b"]},
                         "manifest":{"capabilitiesAdded":["prompt:inject"],"capabilitiesRemoved":[]}},
                 "diffFrom":"1.1.0"}
                """,
            ),
        )
        assertEquals("skill/SKILL.md", review.files.first().path)
        assertEquals(listOf("b"), review.diff?.files?.changed)
        assertEquals(listOf("prompt:inject"), review.diff?.manifest?.capabilitiesAdded)
        assertEquals("1.1.0", review.diffFrom)
    }

    @Test fun `acp adapters decode workarounds issues and failures`() {
        val panel = WireJson.decodeFromJsonElement<AcpAdapterOverview>(
            WireJson.parseToJsonElement(
                """
                {"adapters":[{
                  "id":"claude","name":"Claude Code","description":"Agent","version":"0.99.1",
                  "installed":true,"available":true,"signedIn":true,
                  "health":{"state":"ready","message":"Ready"},
                  "workarounds":[{"defect":"d","patch":"p","upstream":"https://example.test/1","dropWhen":"fixed"}],
                  "upstreamIssues":[{"label":"https://example.test/1","url":"https://example.test/1"}],
                  "failures":[{"botId":"b1","botName":"One","at":1700000000000,"text":"stopped"}]
                }],"checked":"2026-11-02","workaroundsPath":"docs/reference/acp-adapter-workarounds.md"}
                """,
            ),
        )
        assertEquals("ready", panel.adapters[0].health.state)
        assertEquals(1, panel.adapters[0].workarounds.size)
        assertEquals("One", panel.adapters[0].failures.first().botName)
        assertFalse(panel.adapters[0].workarounds.first().patch.isEmpty())
    }
}
