package com.codync.android

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ServiceCatalogTest {
    @Test fun servicesCarryTheirNameAddressAndLastCheck() {
        val services = parseServices(
            Json.parseToJsonElement(
                """
                {"services":{
                  "gitea":{"name":"Gitea","url":"https://git.example.com/","auth":"own","autoUpdate":true,
                    "version":"1.22.0","latest":"1.23.0","checkedAt":1700000000000,"error":null,"updateAvailable":true},
                  "paperless":{"name":"Paperless-ngx","url":null,"auth":"app","autoUpdate":false,
                    "version":null,"latest":null,"checkedAt":null,"error":"No address yet","updateAvailable":false}
                }}
                """,
            ),
        )
        assertEquals(listOf("Gitea", "Paperless-ngx"), services.map { it.name })
        val gitea = services[0]
        assertEquals("https://git.example.com/", gitea.url)
        assertEquals("1.22.0", gitea.version)
        assertTrue(gitea.updateAvailable)
        assertTrue(gitea.autoUpdate)
        val paperless = services[1]
        assertNull(paperless.url)
        assertEquals("app", paperless.auth)
        assertEquals("No address yet", paperless.error)
    }

    @Test fun aServiceWithoutANameUsesItsID() {
        val services = parseServices(Json.parseToJsonElement("""{"services":{"umami":{"url":null}}}"""))
        assertEquals("umami", services.single().name)
        assertEquals("own", services.single().auth)
        assertTrue(services.single().autoUpdate)
        assertFalse(services.single().updateAvailable)
    }
}
