package com.codync.android

import com.codync.android.core.X
import com.codync.android.core.XStatus
import kotlinx.serialization.json.buildJsonObject

/** The computer's X account. Null from an older host. */
suspend fun AppStore.xStatus(): XStatus? = runCatching { X.decode(hostQuery("xStatus", buildJsonObject { })) }.getOrNull()

/**
 * Starts the sign-in: the host opens the X page in the browser on the computer and answers with the
 * account once the loopback listener has the code. Nothing here holds a token.
 */
suspend fun AppStore.xSignIn(agentId: String, clientId: String): XStatus =
    X.decode(hostQuery("xSignIn", body("agentId" to agentId, "clientId" to clientId.trim()), timeoutMillis = 660_000))

suspend fun AppStore.xSignOut(): XStatus = X.decode(hostQuery("xSignOut", buildJsonObject { }))

/** Changes the bot that answers on X, keeping the account. */
suspend fun AppStore.setXAgent(agentId: String): XStatus =
    X.decode(hostQuery("setXAgent", body("agentId" to agentId)))
