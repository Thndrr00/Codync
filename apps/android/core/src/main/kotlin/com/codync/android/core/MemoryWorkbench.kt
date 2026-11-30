package com.codync.android.core

import kotlinx.serialization.Serializable

@Serializable data class MemoryWorkbench(val sections: List<MemoryWorkbenchSection>)
@Serializable data class MemoryWorkbenchChoice(val id: String, val label: String)
@Serializable data class MemoryWorkbenchField(val key: String, val label: String, val value: String, val multiline: Boolean, val options: List<MemoryWorkbenchChoice>)
@Serializable data class MemoryWorkbenchAction(val id: String, val label: String, val args: Map<String, String>, val fields: List<MemoryWorkbenchField>, val confirmation: String) {
    fun initialArguments(): Map<String, String> = args + fields.associate { it.key to it.value }
}
@Serializable data class MemoryWorkbenchNode(val id: String, val title: String, val detail: String, val text: String, val links: List<MemoryWorkbenchChoice>, val actions: List<MemoryWorkbenchAction>)
@Serializable data class MemoryWorkbenchSection(val id: String, val title: String, val detail: String, val items: List<MemoryWorkbenchNode>, val actions: List<MemoryWorkbenchAction>)
