package com.codync.android.core

import kotlinx.serialization.Serializable

/** What the host uses until Settings saves another endpoint. */
const val DEFAULT_IMAGE_URL = "https://api.openai.com/v1"

/** What the host asks for until Settings saves another model. */
const val DEFAULT_IMAGE_MODEL = "gpt-image-1"

/**
 * The image provider Settings shows (`imageProvider`): an OpenAI-compatible endpoint, its model, and
 * whether a key is saved on the computer. The key itself never comes back.
 */
@Serializable
data class ImageProvider(
    /** The endpoint and model are saved and a key is in the computer's vault. */
    val configured: Boolean = false,
    val url: String = DEFAULT_IMAGE_URL,
    val model: String = DEFAULT_IMAGE_MODEL,
)
