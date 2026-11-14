package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.ArtifactSlide
import com.codync.android.design.Palette
import com.codync.android.design.Type
import com.codync.android.design.plainButton
import com.kyant.shapes.RoundedRectangle

/** A deck's slides across the top of its viewer: a thumbnail each, the one shown marked. Tapping one shows it. */
@Composable internal fun ArtifactDeckRail(slides: List<ArtifactSlide>, index: Int, select: (Int) -> Unit) {
    val state = rememberLazyListState()
    LaunchedEffect(index) { if (slides.isNotEmpty()) state.scrollToItem(index.coerceIn(0, slides.lastIndex)) }
    LazyRow(
        state = state,
        modifier = Modifier.fillMaxWidth().background(Palette.surface).padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        itemsIndexed(slides) { at, slide ->
            val current = at == index
            Column(
                Modifier.width(116.dp).height(64.dp).clip(RoundedRectangle(10.dp))
                    .background(if (current) Palette.bubbleAgent else Palette.surface)
                    .plainButton { select(at) }
                    .padding(8.dp),
                verticalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("${at + 1}", style = Type.caption2.semibold, color = if (current) Palette.text else Palette.secondary)
                Text(
                    slide.title,
                    style = Type.caption2,
                    color = if (current) Palette.text else Palette.secondary,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

/** The speaker notes of the slide shown, under it; nothing when the slide has none. */
@Composable internal fun ArtifactDeckNotes(slide: ArtifactSlide?) {
    val notes = slide?.notes ?: return
    Column(
        Modifier.fillMaxWidth().heightIn(max = 96.dp).background(Palette.surface)
            .verticalScroll(rememberScrollState()).padding(horizontal = 18.dp, vertical = 10.dp),
    ) {
        Text(notes, style = Type.caption, color = Palette.secondary)
    }
}
