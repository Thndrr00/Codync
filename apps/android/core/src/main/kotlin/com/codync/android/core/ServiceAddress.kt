package com.codync.android.core

import java.net.URI

/**
 * Whether a service answers on this device's own loopback. A phone can't open the computer's
 * service through it: `127.0.0.1` on a phone is the phone itself.
 */
fun isLoopbackService(address: String?): Boolean {
    val host = address?.let { runCatching { URI(it) }.getOrNull() }?.host?.lowercase() ?: return false
    return host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "[::1]"
}
