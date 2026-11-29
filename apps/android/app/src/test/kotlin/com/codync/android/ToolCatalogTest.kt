package com.codync.android

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ToolCatalogTest {
    private fun catalog(json: String) = parseToolCatalog(Json.parseToJsonElement(json))

    private val answer = catalog(
        """
        {"areas":[
          {"id":"terminal","number":11,"title":"Terminal y manejo de archivos","note":"Archivos",
           "tools":[
             {"id":"fzf","name":"fzf","license":"MIT","mode":"Binario","stance":"Sí","note":"Buscador difuso","runnable":true,"installed":true,"version":"0.60.3"},
             {"id":"jq","name":"jq","license":"MIT","mode":"Binario","stance":"Sí","note":"JSON en la terminal","runnable":true,"installed":false,"version":null}
           ]},
          {"id":"search","number":4,"title":"Documentos y búsqueda","note":"Buscar",
           "tools":[
             {"id":"ripgrep","name":"ripgrep","license":"MIT","mode":"Binario","stance":"Sí","note":"grep rápido","runnable":true,"installed":true,"version":"14.1.1"}
           ]}
        ],"installed":2,"runnable":3,"probed":true}
        """,
    )

    @Test fun theAnswerKeepsEveryAreaAndTool() {
        assertEquals(2, answer.areas.size)
        assertEquals(2, answer.installed)
        assertEquals(3, answer.runnable)
        assertTrue(answer.probed)
        val terminal = answer.areas.first()
        assertEquals(11, terminal.number)
        assertEquals("Terminal y manejo de archivos", terminal.title)
        assertEquals(2, terminal.tools.size)
        assertEquals("0.60.3", terminal.tools[0].version)
        assertNull(terminal.tools[1].version)
        assertEquals(false, terminal.tools[1].installed)
    }

    @Test fun installedIsTheDefaultAndAnAreaWithNothingLeftDropsOut() {
        val shown = answer.shown(query = "", all = false)
        assertEquals(listOf("terminal", "search"), shown.map { it.first.id })
        assertEquals(listOf("fzf"), shown[0].second.map { it.id })
    }

    @Test fun showAllKeepsEverythingAndTheSearchMatchesWhatTheDesktopMatches() {
        assertEquals(3, answer.shown(query = "", all = true).sumOf { it.second.size })
        // The note, the license and the verdict are searched, as on the desktop.
        assertEquals(listOf("jq"), answer.shown(query = "JSON", all = true)[0].second.map { it.id })
        assertEquals(listOf("ripgrep"), answer.shown(query = "grep", all = true)[0].second.map { it.id })
        // An area's own name keeps its tools: "Terminal" doesn't appear in fzf's line.
        assertEquals(listOf("fzf"), answer.shown(query = "terminal", all = false)[0].second.map { it.id })
        assertTrue(answer.shown(query = "nothing-like-this", all = true).isEmpty())
    }

    @Test fun aFailedLookStillParsesWhatCameBefore() {
        val empty = catalog("""{"areas":[],"installed":0,"runnable":0,"probed":false}""")
        assertEquals(0, empty.areas.size)
        assertTrue(empty.shown(query = "fzf", all = true).isEmpty())
    }
}
