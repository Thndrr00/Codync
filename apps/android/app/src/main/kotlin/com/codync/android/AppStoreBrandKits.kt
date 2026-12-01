package com.codync.android

import com.codync.android.core.BrandKit
import com.codync.android.core.HostClient

// The brand kits this computer keeps (`brandKits`), read-only on this phone.

/** Empty when the computer can't be reached or its host predates the method. */
suspend fun AppStore.loadBrandKits(): List<BrandKit> =
    runCatching { HostClient.brandKits(ready()) }.getOrDefault(emptyList())
