package com.codync.android.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlinx.serialization.decodeFromString

class MemoryWorkbenchTest {
    @Test fun editingKeepsTheLoadedHashAndCurrentNote() {
        val action = WireJson.decodeFromString<MemoryWorkbenchAction>("""{"id":"save","label":"Edit","args":{"base":"sha256","shared":"false"},"confirmation":"","fields":[{"key":"content","label":"Note","value":"Current note","multiline":true,"options":[]}]}""")
        assertEquals(mapOf("base" to "sha256", "shared" to "false", "content" to "Current note"), action.initialArguments())
    }

    @Test fun everySectionTheHostAddsDecodes() {
        val view = WireJson.decodeFromString<MemoryWorkbench>("""{"sections":[
          {"id":"provenance","title":"Belief sources","detail":"Where it came from","items":[
            {"id":"bot:home.md","title":"home.md","detail":"user · high confidence","text":"Source: a message","links":[],
             "actions":[{"id":"beliefForget","label":"Forget","args":{"file":"home.md","shared":"false","base":"sha256"},"confirmation":"Forget this belief?","fields":[{"key":"reason","label":"Why","value":"","multiline":false,"options":[]}]}]}
          ],"actions":[]},
          {"id":"context","title":"Context","detail":"What opens the session","items":[],"actions":[
            {"id":"contextSource","label":"Leave out","args":{"source":"notesIndex","omit":"true"},"confirmation":"","fields":[]}
          ]},
          {"id":"bench","title":"Benchmark","detail":"Fixed conversation","items":[],"actions":[]},
          {"id":"packs","title":"Knowledge packs","detail":"Read-only knowledge","items":[],"actions":[]}
        ]}""")
        assertEquals(listOf("provenance", "context", "bench", "packs"), view.sections.map { it.id })
        assertEquals("Forget this belief?", view.sections[0].items[0].actions[0].confirmation)
        assertEquals("true", view.sections[1].actions[0].args["omit"])
    }
}
