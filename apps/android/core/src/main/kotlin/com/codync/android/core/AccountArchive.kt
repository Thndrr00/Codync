package com.codync.android.core

import kotlinx.serialization.Serializable

/** What `previewAccountImport` says each item in an account file would do here. */
@Serializable data class AccountImportPreview(val exportedAt: Long, val sections: List<AccountPreviewSection>,
    val notice: String)
@Serializable data class AccountPreviewSection(val section: String, val new: Int, val same: Int,
    val conflicts: Int, val unavailable: Int, val imported: Int, val items: List<AccountPreviewItem>)
@Serializable data class AccountPreviewItem(val title: String, val status: String, val detail: String)

/** What `importAccount` did, section by section, with any item that failed. */
@Serializable data class AccountImportReport(val sections: List<AccountReportSection>,
    val failed: List<AccountImportFailure>)
@Serializable data class AccountReportSection(val section: String, val imported: Int, val skipped: Int)
@Serializable data class AccountImportFailure(val section: String, val title: String, val error: String)
