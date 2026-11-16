package com.codync.android.core

import kotlinx.serialization.Serializable

/** A file the user marked as a bot's design reference (`designReferences`): the look its visual work follows. */
@Serializable data class DesignReference(val id: String, val name: String)
