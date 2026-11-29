package com.codync.android

import kotlinx.serialization.json.buildJsonObject

/** The computer's catalog; `scan` looks for every program again, which takes longer. */
internal suspend fun AppStore.toolCatalog(scan: Boolean = false): ToolCatalog =
    parseToolCatalog(hostCall(if (scan) "toolboxScan" else "toolboxList", buildJsonObject {}, 240_000))
