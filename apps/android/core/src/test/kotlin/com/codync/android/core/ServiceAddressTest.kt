package com.codync.android.core

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ServiceAddressTest {
    @Test
    fun aServiceOnTheComputersLoopbackIsNotOpenedFromAPhone() {
        assertTrue(isLoopbackService("http://127.0.0.1:20128/"))
        assertTrue(isLoopbackService("http://localhost:8384"))
        assertTrue(isLoopbackService("http://[::1]:8080/"))
        assertFalse(isLoopbackService("http://192.168.1.10:8080/"))
        assertFalse(isLoopbackService("https://git.example.com"))
        assertFalse(isLoopbackService(null))
        assertFalse(isLoopbackService("not an address"))
    }
}
