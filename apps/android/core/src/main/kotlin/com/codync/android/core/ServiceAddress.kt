package com.codync.android.core

import java.net.URI

/**
 * Whether a service answers on this device's own loopback. A phone can't open the computer's
 * service through it: `127.0.0.1` on a phone is the phone itself.
 */
fun isLoopbackService(address: String?): Boolean {
    val host = hostOf(address) ?: return false
    return host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "[::1]"
}

/** The address without scheme or path, as `host[:port]`, short enough for a row. */
fun displayHost(address: String?): String? {
    val uri = address?.let { runCatching { URI(it) }.getOrNull() } ?: return null
    val host = uri.host ?: return null
    val shown = if (host.contains(":") && !host.startsWith("[")) "[$host]" else host
    return if (uri.port > 0) "$shown:${uri.port}" else shown
}

private fun hostOf(address: String?): String? =
    address?.let { runCatching { URI(it) }.getOrNull() }?.host?.lowercase()
