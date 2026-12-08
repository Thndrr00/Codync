package com.codync.android.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject

/**
 * The computer's X account, as `xStatus` reports it. Never carries a token (host/src/x): signing in
 * is OAuth 2.0 with PKCE, the browser on the computer authorizes, and the host keeps the tokens.
 */
@Serializable data class XStatus(
    /** The host holds an account. */
    val configured: Boolean = false,
    /** The handle, with its `@`. */
    val handle: String? = null,
    val accountId: String? = null,
    /** The bot that answers there. */
    val agentId: String? = null,
    val agentName: String? = null,
    /** The newest mention already judged, so the next poll asks only for newer ones. */
    val sinceId: String? = null,
    /** The poller's own state: `starting`, or what stopped it. */
    val state: String? = null,
)

/** What the X screen shows, and the words it uses; the host owns the meaning. */
object X {
    fun decode(response: JsonElement): XStatus = WireJson.decodeFromJsonElement(XStatus.serializer(), response.jsonObject)

    /** The OAuth 2.0 client id of an X app: a short token, no spaces. */
    fun clientIdOk(clientId: String): Boolean {
        val value = clientId.trim()
        return value.isNotEmpty() && value.length <= 200 && value.none { it.isWhitespace() }
    }
}
