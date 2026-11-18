package com.codync.android.core

import kotlinx.serialization.Serializable

/**
 * A plugin entry in this computer's registry (`plugins`): an `open-design.json` package that waits in quarantine
 * until its files are approved. Approval is what installs what it carries; nothing is ever executed
 * (docs/features/plugins.md).
 */
@Serializable data class DesignPlugin(
    /** The manifest's name: lowercase letters, digits, `.`, `-` and `_`. */
    val id: String,
    val version: String,
    val title: String = "",
    /** `skill`, `scenario`, `bundle` or `atom`. */
    val kind: String,
    val installed: Boolean = false,
    val approved: Boolean = false,
    val revoked: Boolean = false,
    val sha256: String? = null,
    val signature: String? = null,
    val signedBy: String? = null,
    /** The quarantined folder, while it is there. */
    val path: String? = null,
    /** The manifest's own fields, listed only while its folder is there. */
    val specVersion: String? = null,
    val name: String? = null,
    val description: String? = null,
    val mode: String? = null,
    val capabilities: List<String>? = null,
    val inputs: List<DesignPluginInput>? = null,
    val designSystem: String? = null,
) {
    /** One row per version: a plugin id alone repeats across versions. */
    val identity: String get() = "$id@$version"

    /** Approved files are usable; a revoked version never is again. */
    val usable: Boolean get() = approved && !revoked

    /** Where the entry stands, in one word. */
    val stateLabel: String get() = when {
        revoked -> "Revoked"
        approved -> "Approved"
        installed -> "Quarantined"
        else -> "Not installed"
    }

    companion object {
        /** The first host with the plugin methods; an older one has none, so Extensions leaves Plugins out. */
        const val FIRST_HOST = "2.39.0"
    }
}

/** One value a manifest says a client may ask for. Listed; nothing answers it yet. */
@Serializable data class DesignPluginInput(
    val id: String,
    val label: String,
    val type: String = "text",
    val required: Boolean? = null,
)

/** What `pluginScaffold` writes: a minimal skill plugin to edit. */
@Serializable data class PluginScaffold(
    val path: String,
    val files: List<String>? = null,
    val ok: Boolean? = null,
    val issues: List<PluginIssue>? = null,
)

@Serializable data class PluginIssue(val path: String? = null, val message: String = "")

/** Whether this computer lists plugins; an older host has no `plugins` method. */
fun hasDesignPlugins(hostVersion: String?): Boolean =
    hostVersion != null && !AppVersion.isBelow(hostVersion, DesignPlugin.FIRST_HOST)
