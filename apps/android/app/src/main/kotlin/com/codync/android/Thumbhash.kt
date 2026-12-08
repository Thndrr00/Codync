package com.codync.android

import android.util.Base64
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import com.kyant.shapes.RoundedRectangle
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/**
 * A picture's blurred preview (`thumbhash`, OpenBot 0.84.0): a few bytes the host sends with the
 * message, drawn scaled up while the picture downloads, so the chat never flashes an empty box.
 * The decoder follows `thumbHashToRGBA` of the ThumbHash algorithm; anything malformed draws nothing.
 */
internal object Thumbhash {
    /** The picture's average color as an ARGB int, for a placeholder smaller than a decoded tile. */
    fun average(argb: String?): Int? = rgba(argb)?.let { picture ->
        var r = 0L; var g = 0L; var b = 0L
        val pixels = picture.w * picture.h
        for (i in 0 until pixels) {
            r += picture.rgba[i * 4].toLong(); g += picture.rgba[i * 4 + 1].toLong(); b += picture.rgba[i * 4 + 2].toLong()
        }
        argbColor((r / pixels).toInt(), (g / pixels).toInt(), (b / pixels).toInt())
    }

    /** The decoded preview, 32 px on its longest side, or null when `argb` isn't a ThumbHash. */
    fun rgba(argb: String?): Picture? {
        if (argb.isNullOrBlank()) return null
        val hash = try { Base64.decode(argb, Base64.DEFAULT) } catch (_: IllegalArgumentException) { return null }
        if (hash.size < 5 || hash.size > 66) return null
        return try { decode(hash) } catch (_: Exception) { null }
    }

    /** `thumbHashToRGBA`: the DCT terms of L, P, Q (and A) back into a small RGBA picture. */
    private fun decode(hash: ByteArray): Picture {
        val header24 = (hash[0].toInt() and 255) or ((hash[1].toInt() and 255) shl 8) or ((hash[2].toInt() and 255) shl 16)
        val header16 = (hash[3].toInt() and 255) or ((hash[4].toInt() and 255) shl 8)
        val lDc = (header24 and 63) / 63f
        val pDc = ((header24 shr 6) and 63) / 31.5f - 1f
        val qDc = ((header24 shr 12) and 63) / 31.5f - 1f
        val lScale = ((header24 shr 18) and 31) / 31f
        val hasAlpha = header24 shr 23
        val pScale = ((header16 shr 3) and 63) / 63f
        val qScale = ((header16 shr 9) and 63) / 63f
        val isLandscape = header16 shr 15
        val lx = max(3, if (isLandscape != 0) (if (hasAlpha != 0) 5 else 7) else header16 and 7)
        val ly = max(3, if (isLandscape != 0) header16 and 7 else (if (hasAlpha != 0) 5 else 7))
        val aDc = if (hasAlpha != 0) (hash[5].toInt() and 15) / 15f else 1f
        val aScale = (hash[5].toInt() shr 4) / 15f
        val acStart = if (hasAlpha != 0) 6 else 5
        var acIndex = 0

        fun channel(nx: Int, ny: Int, scale: Float): FloatArray {
            val ac = ArrayList<Float>()
            for (cy in 0 until ny) {
                var cx = if (cy > 0) 0 else 1
                while (cx * ny < nx * (ny - cy)) {
                    val packing = (hash[acStart + (acIndex shr 1)].toInt() shr ((acIndex and 1) shl 2)) and 15
                    acIndex++
                    ac.add((packing / 7.5f - 1f) * scale)
                    cx++
                }
            }
            return ac.toFloatArray()
        }

        val lAc = channel(lx, ly, lScale)
        // Saturation is boosted 1.25x to compensate for quantization.
        val pAc = channel(3, 3, pScale * 1.25f)
        val qAc = channel(3, 3, qScale * 1.25f)
        val aAc = if (hasAlpha != 0) channel(5, 5, aScale) else FloatArray(0)

        val lxRatio = (if (isLandscape != 0) (if (hasAlpha != 0) 5 else 7) else hash[3].toInt() and 7).toFloat()
        val lyRatio = (if (isLandscape != 0) hash[3].toInt() and 7 else (if (hasAlpha != 0) 5 else 7)).toFloat()
        val ratio = lxRatio / lyRatio
        val w = (if (ratio > 1f) 32f else 32f * ratio).roundToInt().coerceIn(1, 32)
        val h = (if (ratio > 1f) 32f / ratio else 32f).roundToInt().coerceIn(1, 32)

        val rgba = ByteArray(w * h * 4)
        val fx = FloatArray(8)
        val fy = FloatArray(8)
        for (y in 0 until h) {
            for (x in 0 until w) {
                var l = lDc
                var p = pDc
                var q = qDc
                var a = aDc
                for (cx in 0 until max(lx, if (hasAlpha != 0) 5 else 3)) fx[cx] = cos(PI.toFloat() / w * (x + .5f) * cx)
                for (cy in 0 until max(ly, if (hasAlpha != 0) 5 else 3)) fy[cy] = cos(PI.toFloat() / h * (y + .5f) * cy)
                var j = 0
                for (cy in 0 until ly) {
                    var cx = if (cy > 0) 0 else 1
                    while (cx * ly < lx * (ly - cy)) {
                        l += lAc[j] * fx[cx] * fy[cy] * 2f
                        cx++; j++
                    }
                }
                j = 0
                for (cy in 0 until 3) {
                    var cx = if (cy > 0) 0 else 1
                    while (cx < 3 - cy) {
                        val f = fx[cx] * fy[cy] * 2f
                        p += pAc[j] * f
                        q += qAc[j] * f
                        cx++; j++
                    }
                }
                if (hasAlpha != 0) {
                    j = 0
                    for (cy in 0 until 5) {
                        var cx = if (cy > 0) 0 else 1
                        while (cx < 5 - cy) {
                            a += aAc[j] * fx[cx] * fy[cy] * 2f
                            cx++; j++
                        }
                    }
                }
                val b = l - 2f / 3f * p
                val r = (3f * l - b + q) / 2f
                val g = r - q
                val i = (x + y * w) * 4
                rgba[i] = (255f * min(1f, max(0f, r))).roundToInt().toByte()
                rgba[i + 1] = (255f * min(1f, max(0f, g))).roundToInt().toByte()
                rgba[i + 2] = (255f * min(1f, max(0f, b))).roundToInt().toByte()
                rgba[i + 3] = (255f * min(1f, max(0f, a))).roundToInt().toByte()
            }
        }
        return Picture(w, h, rgba)
    }

    internal class Picture(val w: Int, val h: Int, val rgba: ByteArray) {
        fun bitmap(): ImageBitmap = ImageBitmap(w, h).apply {
            val pixels = IntArray(w * h)
            for (i in pixels.indices) {
                val b = i * 4
                pixels[i] = argbColor(rgba[b].toInt() and 255, rgba[b + 1].toInt() and 255, rgba[b + 2].toInt() and 255)
            }
            setPixels(pixels)
        }
    }
}

private fun argbColor(r: Int, g: Int, b: Int): Int = (0xFF shl 24) or (r.coerceIn(0, 255) shl 16) or (g.coerceIn(0, 255) shl 8) or b.coerceIn(0, 255)

/** The blurred preview of a picture, stretched to `Modifier`, while its file downloads (openbot 0.84.0). */
@Composable internal fun ThumbhashPlaceholder(argb: String, modifier: Modifier, scale: ContentScale = ContentScale.Crop) {
    val bitmap = remember(argb) { Thumbhash.rgba(argb)?.bitmap() }
    if (bitmap != null) Image(bitmap, contentDescription = null, modifier = modifier.clip(RoundedRectangle(16.dp)), contentScale = scale)
}