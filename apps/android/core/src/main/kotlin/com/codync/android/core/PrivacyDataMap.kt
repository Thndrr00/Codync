package com.codync.android.core

import kotlinx.serialization.Serializable

@Serializable data class PrivacyDataMap(val policyUrl: String, val entries: List<PrivacyDataEntry>)
@Serializable data class PrivacyDataEntry(val id: String, val title: String, val location: String,
    val retention: String, val egress: String, val manageUrl: String)
