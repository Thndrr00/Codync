package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class BackupTest {
    @Test fun `status keeps the schedule key and records`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":true,"cadence":"weekly","hour":3,"weekday":1,"lastRunAt":10,"nextRunAt":20,"keyFingerprint":"abcd","cloudReady":true,"backups":[{"id":"bkp-1","sha256":"ff","size":2048,"createdAt":10}],"notice":"Encrypted.","restoreNotice":"Preview first."}"""))
        assertEquals("weekly", status.cadence)
        assertEquals("bkp-1", status.backups.first().id)
        assertEquals(2048L, status.backups.first().size)
        assertNull("an older host without lastError reads as nothing wrong", status.failure)
    }

    @Test fun `a cloud that is not ready says so`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":false,"cadence":"daily","hour":3,"weekday":1,"lastRunAt":null,"nextRunAt":null,"keyFingerprint":null,"cloudReady":false,"backups":[],"notice":"","restoreNotice":""}"""))
        assertFalse(status.cloudReady)
        assertEquals(0, status.backups.size)
    }

    @Test fun `a failed schedule keeps why and when it retries`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":true,"cadence":"daily","hour":3,"weekday":1,"lastError":"the Codync cloud is unreachable","lastErrorAt":30,"retryAt":40,"keyFingerprint":"abcd","cloudReady":true,"backups":[],"notice":"","restoreNotice":""}"""))
        assertEquals("the Codync cloud is unreachable", status.lastError)
        assertEquals(30L, status.lastErrorAt)
        assertEquals(40L, status.retryAt)
        assertEquals(BackupFailure("the Codync cloud is unreachable", 40L), status.failure)
    }

    @Test fun `a failure from a manual run shows with no retry`() {
        val status = WireJson.decodeFromJsonElement<BackupStatus>(WireJson.parseToJsonElement(
            """{"enabled":false,"cadence":"daily","hour":3,"weekday":1,"lastError":"This account is too large for a cloud backup","lastErrorAt":5,"keyFingerprint":"abcd","cloudReady":true,"backups":[],"notice":"","restoreNotice":""}"""))
        assertEquals("This account is too large for a cloud backup", status.failure?.reason)
        assertNull(status.failure?.retryAt)
    }

    @Test fun `recovering a key says whether a backup proved it`() {
        val proven = WireJson.decodeFromJsonElement<BackupKeyRecovered>(WireJson.parseToJsonElement(
            """{"keyFingerprint":"abcd1234","checked":true}"""))
        assertTrue(proven.checked)
        val accepted = WireJson.decodeFromJsonElement<BackupKeyRecovered>(WireJson.parseToJsonElement(
            """{"keyFingerprint":"abcd1234"}"""))
        assertFalse("a new install with no backup yet takes the code unproven", accepted.checked)
    }

    @Test fun `the restore wizard asks for the key before the preview`() {
        val withKey = status(key = "abcd1234")
        assertEquals(RestoreStep.Choose, withKey.restoreStep("", null))
        assertEquals(RestoreStep.Preview, withKey.restoreStep("bkp-1", null))
        assertEquals(RestoreStep.Restore, withKey.restoreStep("bkp-1", "bkp-1"))
        assertEquals("a preview of another backup does not carry over", RestoreStep.Preview,
            withKey.restoreStep("bkp-2", "bkp-1"))
        val withoutKey = status(key = null)
        assertEquals(RestoreStep.Key, withoutKey.restoreStep("bkp-1", null))
        assertEquals("a preview can't skip the key", RestoreStep.Key, withoutKey.restoreStep("bkp-1", "bkp-1"))
    }

    private fun status(key: String?) = BackupStatus(enabled = true, cadence = "daily", hour = 3, weekday = 1,
        keyFingerprint = key, cloudReady = true, backups = emptyList(), notice = "", restoreNotice = "")
}
