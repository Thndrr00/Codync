package com.codync.android.core

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * The JSON catalogs are one shared bundle: iOS ships them, the desktop imports them, the terminal
 * embeds them and Android uses this directory as its asset source. A bad import wrote an ASCII `?`
 * where the source had a non-ASCII letter (German "einschlie?en" for "einschlie" + eszett + "en"),
 * so any `?` a key was not written with is damage a person would read mid-sentence.
 */
class LanguageCatalogEncodingTest {
    private val directory = File("../ios/Kit/Sources/CodyncKit/Resources/Languages")

    @Test fun `no shipped value carries a question mark its key was not written with`() {
        val names = listOf("zh-Hans", "zh-Hant", "ja", "ko", "fr", "de", "es", "pt-BR", "ru", "ar")
        for (name in names) {
            val catalog = Json.parseToJsonElement(directory.resolve("$name.json").readText()) as JsonObject
            for ((key, element) in catalog) {
                val value = element.jsonPrimitive.content
                assertTrue("$name: $key -> $value", !value.contains('?') || key.contains('?'))
                assertTrue(
                    "$name: $key -> $value",
                    value.count { it == '?' } <= key.count { it == '?' },
                )
            }
        }
    }
}
