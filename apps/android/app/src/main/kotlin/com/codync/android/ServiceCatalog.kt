package com.codync.android

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull

/** One of the user's own web services, as `servicesStatus` answers it (iOS `ServiceCatalog`). */
internal data class ServiceEntry(
    val id: String,
    val name: String,
    val url: String?,
    /** The address this computer knows for the service when it has none of its own. */
    val defaultUrl: String?,
    val auth: String,
    val autoUpdate: Boolean,
    val version: String?,
    val latest: String?,
    val checkedAt: Long?,
    val error: String?,
    val updateAvailable: Boolean,
)

/** The services by name, so a phone shows the computer's list without its own copy. */
internal fun parseServices(answer: JsonElement): List<ServiceEntry> =
    answer.jsonObject["services"]?.jsonObject.orEmpty().map { (id, value) ->
        val service = value.jsonObject
        ServiceEntry(
            id = id,
            name = service.text("name") ?: id,
            url = service.text("url"),
            defaultUrl = service.text("defaultUrl"),
            auth = service.text("auth") ?: "own",
            autoUpdate = service["autoUpdate"]?.jsonPrimitive?.booleanOrNull != false,
            version = service.text("version"),
            latest = service.text("latest"),
            checkedAt = service["checkedAt"]?.jsonPrimitive?.longOrNull,
            error = service.text("error"),
            updateAvailable = service["updateAvailable"]?.jsonPrimitive?.booleanOrNull == true,
        )
    }.sortedBy { it.name.lowercase() }
