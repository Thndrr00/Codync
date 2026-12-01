package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class BackupTest {
    @Test fun `status keeps the schedule key and records`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":true,"cadence":"weekly","hour":3,"weekday":1,"lastRunAt":10,"nextRunAt":20,"keyFingerprint":"abcd","cloudReady":true,"backups":[{"id":"bkp-1","sha256":"ff","size":2048,"createdAt":10}],"notice":"Encrypted.","restoreNotice":"Preview first."}"""))
        assertEquals("weekly", status.cadence)
        assertEquals("bkp-1", status.backups.first().id)
        assertEquals(2048L, status.backups.first().size)
    }
    @Test fun `a cloud that is not ready says so`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":false,"cadence":"daily","hour":3,"weekday":1,"lastRunAt":null,"nextRunAt":null,"keyFingerprint":null,"cloudReady":false,"backups":[],"notice":"","restoreNotice":""}"""))
        assertFalse(status.cloudReady)
        assertEquals(0, status.backups.size)
    }
}
