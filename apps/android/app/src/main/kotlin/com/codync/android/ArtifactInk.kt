package com.codync.android

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import androidx.compose.foundation.Canvas as ComposeCanvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/**
 * Draws over the artifact's snapshot with a finger or a stylus, then adds the frame as a comment's `shot` (base64 PNG,
 * decoded at most [MAX_SHOT] bytes on the host). The artifact's own scrolling waits until the overlay closes.
 */
@Composable internal fun ArtifactInkOverlay(background: Bitmap?, onCancel: () -> Unit, onSubmit: (String, ByteArray) -> Unit) {
    var strokes by remember { mutableStateOf<List<List<Offset>>>(emptyList()) }
    var current by remember { mutableStateOf<List<Offset>>(emptyList()) }
    var canvasSize by remember { mutableStateOf(IntSize.Zero) }
    var note by remember { mutableStateOf("") }
    var sending by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val accent = Palette.accent
    val backgroundInk = Palette.background
    val scope = rememberCoroutineScope()

    fun submit() {
        if (sending || strokes.isEmpty()) return
        sending = true
        val all = strokes
        val size = canvasSize
        val ink = accent.toArgb()
        scope.launch {
            val png = withContext(Dispatchers.Default) { renderPng(background, all, size, ink) }
            sending = false
            if (png == null) error = "Couldn't save the drawing."
            else onSubmit(note.trim(), png)
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            IconButton("Cancel drawing", "xmark", action = onCancel)
            Text("Annotate", Modifier.weight(1f), style = Type.body.semibold, color = Palette.text)
            if (sending) Spinner(18.dp) else IconButton("Add comment", "checkmark", enabled = strokes.isNotEmpty()) { submit() }
        }
        Box(Modifier.weight(1f).fillMaxWidth()) {
            ComposeCanvas(Modifier.fillMaxSize().onSizeChanged { canvasSize = it }
                .pointerInput(Unit) {
                    detectDragGestures(
                        onDragStart = { current = listOf(it) },
                        onDrag = { change, _ -> current = current + change.position },
                        onDragEnd = {
                            if (current.isNotEmpty()) strokes = strokes + listOf(current)
                            current = emptyList()
                        },
                        onDragCancel = { current = emptyList() },
                    )
                }) {
                if (background != null) {
                    drawImage(background.asImageBitmap(), dstOffset = IntOffset.Zero,
                        dstSize = IntSize(size.width.roundToInt(), size.height.roundToInt()))
                } else {
                    drawRect(backgroundInk)
                }
                for (stroke in strokes + listOf(current)) drawInkStroke(this, stroke, accent)
            }
            error?.let {
                Text(it, Modifier.align(Alignment.TopCenter).padding(12.dp), style = Type.caption, color = Palette.danger)
            }
        }
        Column(Modifier.fillMaxWidth().background(Palette.surface).padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            PlainTextField(note, { note = it }, Modifier.fillMaxWidth().heightIn(min = 44.dp), "What to change here", minLines = 1, maxLines = 3)
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                SecondaryButton("Clear", enabled = strokes.isNotEmpty()) { strokes = emptyList() }
                Box(Modifier.weight(1f))
                PrimaryButton(if (sending) "Adding…" else "Add comment", enabled = !sending && strokes.isNotEmpty()) { submit() }
            }
        }
    }
}

/** One polyline in the accent ink: a round 6 px stroke, or a dot for a tap. */
private fun drawInkStroke(draw: DrawScope, points: List<Offset>, ink: Color) {
    when {
        points.isEmpty() -> {}
        points.size == 1 -> draw.drawCircle(ink, radius = 3f, center = points.first())
        else -> {
            val path = Path().apply { moveTo(points.first().x, points.first().y); for (point in points.drop(1)) lineTo(point.x, point.y) }
            draw.drawPath(path, ink, style = Stroke(width = 6f, cap = StrokeCap.Round, join = StrokeJoin.Round))
        }
    }
}

/** The host keeps a comment's shot at 512 KiB decoded (`artifact_comments::MAX_SHOT`). */
private const val MAX_SHOT = 512 * 1024

/** The artifact snapshot with the strokes burned in, as a PNG under the host's cap. */
private fun renderPng(background: Bitmap?, strokes: List<List<Offset>>, size: IntSize, ink: Int): ByteArray? {
    if (size.width <= 1 || size.height <= 1) return null
    var scale = min(1f, 1200f / max(size.width, size.height))
    repeat(4) {
        val width = (size.width * scale).roundToInt().coerceAtLeast(1)
        val height = (size.height * scale).roundToInt().coerceAtLeast(1)
        val out = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(out)
        canvas.drawColor(android.graphics.Color.WHITE)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        background?.let { canvas.drawBitmap(it, null, android.graphics.Rect(0, 0, width, height), paint) }
        val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = ink
            style = Paint.Style.STROKE
            strokeWidth = 6f * scale
            strokeCap = Paint.Cap.ROUND
            strokeJoin = Paint.Join.ROUND
        }
        for (points in strokes) {
            if (points.size == 1) {
                val dot = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ink; style = Paint.Style.FILL }
                canvas.drawCircle(points[0].x * scale, points[0].y * scale, 3f * scale, dot)
            } else if (points.size > 1) {
                val path = android.graphics.Path().apply {
                    moveTo(points[0].x * scale, points[0].y * scale)
                    for (point in points.drop(1)) lineTo(point.x * scale, point.y * scale)
                }
                canvas.drawPath(path, stroke)
            }
        }
        val bytes = ByteArrayOutputStream().use { stream ->
            out.compress(Bitmap.CompressFormat.PNG, 100, stream)
            stream.toByteArray()
        }
        out.recycle()
        if (bytes.size <= MAX_SHOT) return bytes
        scale *= 0.72f
    }
    return null
}
