package com.codync.android.core

import kotlinx.serialization.Serializable

/** One service this computer runs (`servicesOverview`): n8n, OpenDesign or ComfyUI, sanitized for a phone. */
@Serializable data class ServiceStatus(
    val id: String,
    val name: String,
    val enabled: Boolean = false,
    val state: String = "stopped",
    val port: Int? = null,
    val version: String? = null,
    val queue: ServiceQueue? = null,
) {
    val stateLabel: String
        get() = when (state) {
            "running" -> "Running"
            "starting" -> "Starting…"
            "missing" -> "Not installed"
            "error" -> "Not running"
            else -> "Stopped"
        }
}

/** What a service is doing now; only ComfyUI reports a queue today. */
@Serializable data class ServiceQueue(
    val available: Boolean = false,
    val running: Int = 0,
    val pending: Int = 0,
) {
    val summary: String
        get() = when {
            !available -> "Queue unavailable"
            running + pending == 0 -> "Queue empty"
            else -> "$running running · $pending waiting"
        }
}

@Serializable data class ServicesOverview(val services: List<ServiceStatus> = emptyList())
