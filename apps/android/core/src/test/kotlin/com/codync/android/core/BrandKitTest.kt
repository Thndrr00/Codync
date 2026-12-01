package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class BrandKitTest {
    @Test fun `brand kits keep their swatch, followers, fonts, logos and rules`() {
        val answer = WireJson.parseToJsonElement("""{"kits":[{"id":"kit-acme-1a2b","name":"Acme","description":"The site and the deck",
            "sourceUrl":"https://acme.example","base":"neutral","systemId":"kit-acme-1a2b",
            "swatch":{"background":"#ffffff","surface":"#f4f4f4","text":"#141414","accent":"#ff4d00"},
            "rules":["Use the accent for actions only."],
            "logos":[{"kind":"icon","url":"https://acme.example/favicon.ico"}],
            "fonts":[{"family":"Inter","role":"heading","available":true,"fallback":"Inter"}],
            "bots":[{"id":"b1","name":"Mika","kind":"bot"}],"createdAt":1,"updatedAt":2}]}""")
        val kit = BrandKit.list(answer).single()
        assertEquals("Acme", kit.name)
        assertEquals("#ff4d00", kit.swatch.accent)
        assertEquals("Icon", kit.logos.single().kindLabel)
        assertEquals("heading · installed", kit.fonts.single().detail)
        assertEquals("Mika", kit.botsLine)
        assertEquals("1 logo", kit.logosLine)
        assertEquals("Inter (heading)", kit.fontsLine)
        assertEquals(listOf("Use the accent for actions only."), kit.rules)
    }

    @Test fun `a bare kit keeps the defaults an older host omits`() {
        val kit = BrandKit.list(WireJson.parseToJsonElement("""{"kits":[{"id":"kit-bare"}]}""")).single()
        assertEquals("kit-bare", kit.name)
        assertEquals("neutral", kit.base)
        assertEquals("kit-bare", kit.systemId)
        assertEquals("No bot follows it yet", kit.botsLine)
        assertEquals("0 logos", kit.logosLine)
        assertEquals("No font listed", kit.fontsLine)
        assertTrue(kit.rules.isEmpty())
    }

    @Test fun `a kit without an id or an answer in another shape is left out`() {
        assertTrue(BrandKit.list(WireJson.parseToJsonElement("""{"kits":[{"name":"No id"}]}""")).isEmpty())
        assertTrue(BrandKit.list(WireJson.parseToJsonElement("[]")).isEmpty())
        assertTrue(BrandKit.list(WireJson.parseToJsonElement("""{"kits":"no"}""")).isEmpty())
    }

    @Test fun `a missing font says what to use instead`() {
        val font = BrandKitFont("Iowan Old Style", "heading", available = false, fallback = "Georgia, serif")
        assertEquals("heading · not installed; use Georgia, serif", font.detail)
        val older = BrandKitFont("Inter", "body", available = null, fallback = null)
        assertEquals("body", older.detail)
        assertNull(BrandKit.list(WireJson.parseToJsonElement("""{"kits":[{"id":"kit-bare"}]}""")).single().sourceUrl)
    }
}
