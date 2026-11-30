package com.codync.android

import com.codync.android.core.HostClient
import com.codync.android.core.StudioOverview

// The computer's OpenDesign studio as every client reads it (`studioOverview`).

/** Null when the computer can't be reached or its host predates the method. */
suspend fun AppStore.loadStudioOverview(): StudioOverview? =
    runCatching { HostClient.studioOverview(ready()) }.getOrNull()
