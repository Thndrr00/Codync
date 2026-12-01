package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SubscriptionTest {
    @Test fun `the free default has no hosted allowance`() {
        val status = WireJson.decodeFromJsonElement<SubscriptionStatus>(WireJson.parseToJsonElement(
            """{"plan":"local","status":"localOnly","provider":{"name":"local","label":"This computer","available":false,"notice":"No provider."},
               "hostedComputer":null,"limits":{"hostedComputers":0,"vcpus":0,"memoryGb":0,"diskGb":0,"cpuHoursPerMonth":0,"storageGb":0,"backupDays":0,"graceDays":0,"keepStoppedDays":0},
               "usage":null,"periodEnd":null,"graceEndsAt":null,"keepStoppedUntil":null,"plansUrl":null,"manageUrl":null,
               "actions":{"canRetry":false,"canPrepareMigration":false,"canChoosePlan":false,"canManageBilling":false},
               "migration":{"state":"none","exportedAt":null,"bundleBytes":0,"bots":0,"routines":0,"memoryNotes":0,"artifacts":0},
               "notice":"This computer works on its own.","nextStep":"Nothing to set up.","activity":[],
               "localNotice":"This computer keeps working.","billingNotice":"The app is free.","limitsNotice":"No hosted allowance.","warning":null}"""))
        assertEquals("local", status.plan)
        assertEquals("localOnly", status.status)
        assertEquals(0, status.limits.hostedComputers)
        assertFalse(status.provider.available)
        assertTrue(status.activity.isEmpty())
        assertNull(status.hostedComputer)
    }

    @Test fun `a managed plan keeps its machine, limits, usage and migration`() {
        val status = WireJson.decodeFromJsonElement<SubscriptionStatus>(WireJson.parseToJsonElement(
            """{"plan":"managed","status":"active","provider":{"name":"fake","label":"fake","available":true,"notice":"Ready."},
               "hostedComputer":{"id":"m1","name":"Desk","state":"running","provider":"fake","address":"10.0.0.4","region":null,"createdAt":1},
               "limits":{"hostedComputers":1,"vcpus":2,"memoryGb":4,"diskGb":40,"cpuHoursPerMonth":10,"storageGb":8,"backupDays":7,"graceDays":14,"keepStoppedDays":30},
               "usage":{"cpuHours":12.5,"storageGb":6,"hostedComputers":1,"periodStart":1,"periodEnd":2},
               "periodEnd":9999999999999,"graceEndsAt":null,"keepStoppedUntil":null,"plansUrl":"https://codync.dev/cloud","manageUrl":null,
               "actions":{"canRetry":false,"canPrepareMigration":false,"canChoosePlan":true,"canManageBilling":false},
               "migration":{"state":"ready","exportedAt":3,"bundleBytes":100,"bots":2,"routines":1,"memoryNotes":3,"artifacts":0},
               "notice":"Your Codync Cloud computer is ready.","nextStep":"Pair your phone.",
               "activity":[{"at":4,"action":"The cloud computer is ready"}],
               "localNotice":"This computer keeps working.","billingNotice":"Billing.","limitsNotice":"Limits.","warning":null}"""))
        assertEquals("m1", status.hostedComputer?.id)
        assertEquals(2, status.limits.vcpus)
        assertEquals(12.5, status.usage?.cpuHours)
        assertEquals(2, status.migration.bots)
        assertEquals("ready", status.migration.state)
        assertEquals("The cloud computer is ready", status.activity.single().action)
        assertTrue(status.actions.canChoosePlan)
        assertFalse(status.actions.canRetry)
    }
}
