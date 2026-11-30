package com.codync.android.core

import kotlinx.serialization.Serializable

@Serializable data class SecurityCenter(val signKey: String, val boxKey: String,
    val devices: List<SecurityDevice>, val activity: List<SecurityActivity>,
    val revocationNotice: String, val activityNotice: String)
@Serializable data class SecurityDevice(val key: String, val name: String, val platform: String,
    val source: String, val scopes: List<String>, val createdAt: Long, val lastSeenAt: Long? = null,
    val leaseUntil: Long? = null, val connected: Boolean, val isCurrent: Boolean,
    val canRevoke: Boolean, val alerts: List<String>)
@Serializable data class SecurityActivity(val at: Long, val action: String)
