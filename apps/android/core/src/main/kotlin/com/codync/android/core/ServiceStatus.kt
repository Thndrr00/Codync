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
    val bootstrap: ServiceBootstrap? = null,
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

/** Where ComfyUI's first-run install stands (`comfyBootstrap*`); the install itself is a desktop action. */
@Serializable data class ServiceBootstrap(
    val phase: String = "idle",
    val error: String? = null,
    val needed: Boolean = false,
) {
    /** Whether a phone should say anything: no checkout yet, or why the last attempt stopped. */
    val summary: String?
        get() = when {
            !error.isNullOrEmpty() -> error
            needed -> "No checkout yet. Set it up from Settings on the computer."
            else -> null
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
