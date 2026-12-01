package com.codync.android.core

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class OmniRouteTest {
    @Test fun `a bot decodes the three modes and keeps the host's combo`() {
        val bot = HostClient.decode(Json.parseToJsonElement("""{"id":"b","name":"Scout","backend":"claude",
            "omniroute":{"mode":"onQuota","model":"glm/glm-5.2","autostart":false}}""").jsonObject)
        assertEquals(OmniRouteMode.OnQuota, bot.omniroute?.mode)
        assertEquals("glm/glm-5.2", bot.omniroute?.model)
        assertEquals(false, bot.omniroute?.autostart)
        val now = HostClient.decode(Json.parseToJsonElement("""{"id":"b","name":"Scout","backend":"codex",
            "omniroute":{"mode":"now","model":null}}""").jsonObject)
        assertEquals(OmniRouteMode.Now, now.omniroute?.mode)
        assertNull(now.omniroute?.model)
        assertTrue("an older host's bot", HostClient.decode(Json.parseToJsonElement("""{"id":"b","name":"S"}""").jsonObject).omniroute == null)
    }

    @Test fun `a new draft starts off and sends the host a well formed route`() {
        val draft = BotDraft(name = "Scout", backend = "claude")
        assertEquals(OmniRouteMode.Off, draft.omniroute.mode)
        assertTrue(draft.omniroute.autostart)
        assertNull(draft.omniroute.model)

        val on = draft.copy(omniroute = OmniRouteSettings(mode = OmniRouteMode.Now, model = "auto"))
        val route = on.body().getValue("omniroute").jsonObject
        assertEquals("now", route.getValue("mode").toString().trim('"'))
        assertEquals("auto", route.getValue("model").toString().trim('"'))
        assertEquals("true", route.getValue("autostart").toString())
    }

    @Test fun `a template carries the bot's setup, not this computer's gateway`() {
        val draft = BotDraft(name = "Scout", backend = "claude",
            omniroute = OmniRouteSettings(mode = OmniRouteMode.OnQuota, model = "auto"))
        assertFalse(draft.template().contains("omniroute"))
    }

    @Test fun `a saved route rebases like every other field`() {
        val base = BotDraft(id = "b", name = "Scout")
        val fresh = base.copy(omniroute = OmniRouteSettings(mode = OmniRouteMode.Now))
        assertEquals(OmniRouteMode.Now, base.copy(description = "Review PRs").rebased(base, fresh).omniroute.mode)
        // A route changed here while the editor was open stays.
        val mine = base.copy(omniroute = OmniRouteSettings(mode = OmniRouteMode.OnQuota))
        assertEquals(OmniRouteMode.OnQuota, mine.rebased(base, fresh).omniroute.mode)
    }
}
