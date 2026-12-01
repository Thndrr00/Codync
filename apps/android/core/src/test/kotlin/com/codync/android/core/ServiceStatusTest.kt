package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ServiceStatusTest {
    @Test fun `a services overview decodes every service`() {
        val overview = WireJson.decodeFromJsonElement<ServicesOverview>(
            WireJson.parseToJsonElement(
                """
                {"services":[
                  {"id":"n8n","name":"n8n","enabled":true,"state":"running","port":5678,"version":"1.90.0"},
                  {"id":"opendesign","name":"OpenDesign","enabled":false,"state":"stopped","port":7456,"version":null},
                  {"id":"comfyui","name":"ComfyUI","enabled":true,"state":"running","port":8188,"version":"0.3.64",
                   "queue":{"available":true,"running":1,"pending":2,"items":[]}}
                ]}
                """,
            ),
        )
        assertEquals(3, overview.services.size)
        assertEquals("Running", overview.services[0].stateLabel)
        assertEquals(5678, overview.services[0].port ?: -1)
        assertEquals("Stopped", overview.services[1].stateLabel)
        assertEquals(1, overview.services[2].queue?.running)
        assertEquals(2, overview.services[2].queue?.pending)
    }

    @Test fun `an empty services answer stays empty`() {
        val overview = WireJson.decodeFromJsonElement<ServicesOverview>(
            WireJson.parseToJsonElement("""{"services":[]}"""),
        )
        assertTrue(overview.services.isEmpty())
    }
}
