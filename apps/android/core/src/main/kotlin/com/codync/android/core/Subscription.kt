package com.codync.android.core

import kotlinx.serialization.Serializable

/** Codync Cloud on one computer (`subscriptionStatus`); the free default is `localOnly`. */
@Serializable data class SubscriptionStatus(
    val plan: String,
    val status: String,
    val provider: SubscriptionProvider,
    val hostedComputer: SubscriptionMachine? = null,
    val limits: SubscriptionLimits,
    val usage: SubscriptionUsage? = null,
    val periodEnd: Long? = null,
    val graceEndsAt: Long? = null,
    val keepStoppedUntil: Long? = null,
    val plansUrl: String? = null,
    val manageUrl: String? = null,
    val actions: SubscriptionActions,
    val migration: SubscriptionMigration,
    val notice: String,
    val nextStep: String,
    val activity: List<SubscriptionActivity> = emptyList(),
    val localNotice: String,
    val billingNotice: String,
    val limitsNotice: String,
    val warning: String? = null,
)

@Serializable data class SubscriptionProvider(
    val name: String,
    val label: String,
    val available: Boolean,
    val notice: String,
)

@Serializable data class SubscriptionMachine(
    val id: String,
    val name: String,
    val state: String,
    val provider: String,
    val address: String? = null,
    val region: String? = null,
    val createdAt: Long? = null,
)

/** What the plan includes; `0` means not included or not reported, never unlimited. */
@Serializable data class SubscriptionLimits(
    val hostedComputers: Int,
    val vcpus: Int,
    val memoryGb: Int,
    val diskGb: Int,
    val cpuHoursPerMonth: Double,
    val storageGb: Double,
    val backupDays: Int,
    val graceDays: Int,
    val keepStoppedDays: Int,
)

@Serializable data class SubscriptionUsage(
    val cpuHours: Double,
    val storageGb: Double,
    val hostedComputers: Int,
    val periodStart: Long? = null,
    val periodEnd: Long? = null,
)

@Serializable data class SubscriptionActions(
    val canRetry: Boolean,
    val canPrepareMigration: Boolean,
    val canChoosePlan: Boolean,
    val canManageBilling: Boolean,
)

@Serializable data class SubscriptionMigration(
    val state: String,
    val exportedAt: Long? = null,
    val bundleBytes: Long,
    val bots: Int,
    val routines: Int,
    val memoryNotes: Int,
    val artifacts: Int,
)

@Serializable data class SubscriptionActivity(val at: Long, val action: String)
