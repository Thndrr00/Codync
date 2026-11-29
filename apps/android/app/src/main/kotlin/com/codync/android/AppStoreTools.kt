package com.codync.android

import kotlinx.serialization.json.buildJsonObject

/** The computer's catalog; the first call looks for every program once, as the desktop page does. */
internal suspend fun AppStore.toolCatalog(scan: Boolean = false): ToolCatalog {
    val first = parseToolCatalog(hostCall(if (scan) "toolboxScan" else "toolboxList", buildJsonObject {}, 240_000))
    if (scan || first.probed) return first
    return parseToolCatalog(hostCall("toolboxScan", buildJsonObject {}, 240_000))
}
