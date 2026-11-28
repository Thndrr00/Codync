package com.codync.android.core

import java.io.IOException
import java.security.MessageDigest
import java.util.Base64
import kotlinx.serialization.json.*

/**
 * An artifact's whole HTML (`exportArtifact`) or a PDF or PNG the computer rendered from it
 * (`exportArtifactFile`): the bytes, checked against the size and SHA-256 the host names, and the
 * artifact as it stood when the export was made.
 */
class ArtifactExport(val artifact: Artifact, val bytes: ByteArray, val format: String?) {
    companion object {
        /** The most one export may be; the host refuses to render past its own, much smaller cap. */
        const val MAX_BYTES = 64L * 1024 * 1024

        /** Reads an export answer, refusing one whose size, hash or format isn't what the caller asked for. */
        fun decode(response: JsonObject, expected: String? = null): ArtifactExport {
            val artifact = Artifact.decode(response.getValue("artifact"))
            val size = response["size"]?.jsonPrimitive?.longOrNull
                ?: throw IOException("The computer returned an invalid export.")
            val data = response["data"]?.jsonPrimitive?.contentOrNull
            val bytes = data?.let { try { Base64.getDecoder().decode(it) } catch (_: IllegalArgumentException) { null } }
                ?: throw IOException("The computer returned an invalid export.")
            if (size !in 0..MAX_BYTES || bytes.size.toLong() != size) {
                throw IOException("The computer returned an invalid export.")
            }
            val sha256 = response["sha256"]?.jsonPrimitive?.contentOrNull
            if (sha256 == null || sha256.length != 64 || sha256 != digest(bytes)) {
                throw IOException("The export failed its integrity check. Try again.")
            }
            val format = response["format"]?.jsonPrimitive?.contentOrNull
            if (expected != null && format != expected) throw IOException("The computer rendered a different format.")
            return ArtifactExport(artifact, bytes, format)
        }

        private fun digest(bytes: ByteArray) =
            MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
    }
}
