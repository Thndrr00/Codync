package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** How a bot uses the local OmniRoute gateway: never, from the first turn, or after its account's limit. */
@Serializable
enum class OmniRouteMode {
    @SerialName("off") Off,
    @SerialName("now") Now,
    @SerialName("onQuota") OnQuota,
}

/** The agents the host can point at OmniRoute (`agent::omniroute::supports`). */
val OMNIROUTE_AGENTS = setOf("claude", "codex", "opencode")

/** A bot's OmniRoute route. The key is not part of it: it lives in the host's vault. */
@Serializable
data class OmniRouteSettings(
    val mode: OmniRouteMode = OmniRouteMode.Off,
    /** The model or combo OmniRoute routes to; null or empty lets OmniRoute choose (`auto`). */
    val model: String? = null,
    /** The host starts the local engine when a routed turn needs it. */
    val autostart: Boolean = true,
)

/** What the host knows about its local OmniRoute, never its key. */
@Serializable
data class OmniRouteStatus(
    val installed: Boolean = false,
    /** Something answers on the port, even before it identifies itself (a dashboard behind a password). */
    val answering: Boolean = false,
    val running: Boolean = false,
    /** Already running before the host started it (a person's own instance). */
    val external: Boolean = false,
    /** A start was asked and the port hasn't opened yet. */
    val starting: Boolean = false,
    val port: Int = 20128,
    val url: String = "http://127.0.0.1:20128",
    val keySaved: Boolean = false,
    /** Null until the engine answers a check. */
    val keyWorks: Boolean? = null,
    val error: String? = null,
)

/** The model ids the local OmniRoute offers, for a bot's picker; never its key. */
@Serializable
data class OmniRouteModels(
    val models: List<String> = emptyList(),
    /** Why there is no list (no key, gateway down); the card keeps its text field. */
    val error: String? = null,
)
