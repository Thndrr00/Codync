package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import com.kyant.shapes.Capsule
import com.kyant.shapes.RoundedRectangle

/** The frame an artifact is shown in ("View in"). The card's thumbnail takes the same choice. */
internal enum class ArtifactDevice(val label: String) {
    None("Full size"),
    IPhone("iPhone 15 Pro"),
    Pixel("Pixel"),
    Desktop("Desktop"),
}

/** The frame choice, kept for the app: the viewer and every card's thumbnail read it. */
internal object ArtifactDeviceChoice {
    var current by mutableStateOf(ArtifactDevice.None)
}

/** An artifact's page at full size, or inside a phone or desktop screen. */
@Composable internal fun ArtifactDeviceFrame(device: ArtifactDevice, content: @Composable () -> Unit) {
    when (device) {
        ArtifactDevice.None -> content()
        ArtifactDevice.Desktop -> Box(Modifier.fillMaxSize().padding(12.dp), contentAlignment = Alignment.Center) {
            Box(Modifier.fillMaxSize().clip(RoundedRectangle(14.dp))) { content() }
        }
        ArtifactDevice.IPhone, ArtifactDevice.Pixel -> {
            val iphone = device == ArtifactDevice.IPhone
            val ratio = if (iphone) 393f / 852f else 412f / 915f
            Box(Modifier.fillMaxSize().padding(12.dp), contentAlignment = Alignment.Center) {
                Box(
                    Modifier.fillMaxHeight().aspectRatio(ratio)
                        .clip(RoundedRectangle(if (iphone) 44.dp else 30.dp))
                        .background(Color.Black)
                        .padding(if (iphone) 9.dp else 8.dp),
                ) {
                    Box(Modifier.fillMaxSize().clip(RoundedRectangle(if (iphone) 34.dp else 22.dp)).background(Color.White)) {
                        content()
                    }
                }
                Box(
                    Modifier.align(Alignment.TopCenter).padding(top = 17.dp)
                        .size(if (iphone) 92.dp else 10.dp, if (iphone) 26.dp else 10.dp)
                        .clip(Capsule()).background(Color.Black),
                )
            }
        }
    }
}

/** The bezel and notch a card's thumbnail draws over itself, so it shows the frame the viewer picked. */
@Composable internal fun ArtifactCardChrome(device: ArtifactDevice) {
    if (device == ArtifactDevice.None) return
    val iphone = device == ArtifactDevice.IPhone
    Box(
        Modifier.fillMaxSize().drawBehind {
            if (device == ArtifactDevice.Desktop) {
                drawRoundRect(color = Color(0xFF1C1C1E), style = Stroke(width = 1.dp.toPx()), cornerRadius = CornerRadius(10.dp.toPx()))
                return@drawBehind
            }
            drawRoundRect(
                color = Color.Black,
                style = Stroke(width = 6.dp.toPx()),
                cornerRadius = CornerRadius(if (iphone) 18.dp.toPx() else 14.dp.toPx()),
            )
            drawRoundRect(
                color = Color.Black,
                topLeft = Offset(size.width / 2 - (if (iphone) 29.dp.toPx() else 4.dp.toPx()), 6.dp.toPx()),
                size = Size(if (iphone) 58.dp.toPx() else 8.dp.toPx(), if (iphone) 16.dp.toPx() else 8.dp.toPx()),
                cornerRadius = CornerRadius(8.dp.toPx()),
            )
        },
    )
}
