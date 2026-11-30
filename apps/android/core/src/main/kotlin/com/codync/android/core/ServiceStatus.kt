package com.codync.android.core

import kotlinx.serialization.Serializable

/** One service this computer runs (`servicesOverview`), sanitized for a phone. */
@Serializable data class ServiceStatus(
    val id: String,
    val name: String,
    val enabled: Boolean = false,
    val state: String = "stopped",
    val port: Int? = null,
    val version: String? = null,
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

@Serializable data class ServicesOverview(val services: List<ServiceStatus> = emptyList())
