package com.codync.android

import android.annotation.SuppressLint
import android.content.Context
import android.view.GestureDetector
import android.view.MotionEvent
import android.view.View
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.viewinterop.AndroidView

/**
 * Artifact `id`'s HTML in a web view of its own: scripts on, no bridge into the app, no files, and an origin of its own,
 * so what it keeps (a tracker's ticks) stays its own. In the viewer (`interactive`) a link the user taps opens in the
 * system browser; the card's preview follows none and is hidden from TalkBack. `slide` scrolls a deck to that slide, and
 * `swipe` follows a sideways fling. `gone`: the artifact crashed its renderer, so this view can't be used again and the
 * caller drops it.
 */
@Composable internal fun ArtifactWebView(id: String, html: String, interactive: Boolean, gone: () -> Unit, modifier: Modifier = Modifier,
                                         slide: Int? = null, swipe: ((Int) -> Unit)? = null) {
    val context = LocalContext.current
    val links = LocalUriHandler.current
    val onGone by rememberUpdatedState(gone)
    val onSwipe by rememberUpdatedState(swipe)
    val view = remember(id) {
        ArtifactView(context, id, interactive, { url -> runCatching { links.openUri(url) } }, { onGone() }) { step -> onSwipe?.invoke(step) }
    }
    AndroidView({ view }, modifier, onRelease = ArtifactView::destroy, update = { it.show(html, slide) })
}

@SuppressLint("SetJavaScriptEnabled", "ViewConstructor")
private class ArtifactView(
    context: Context,
    id: String,
    interactive: Boolean,
    open: (String) -> Unit,
    gone: () -> Unit,
    private val onSwipe: (Int) -> Unit,
) : WebView(context) {
    private var shown: String? = null
    private var shownSlide: Int? = null
    /** Never resolves: relative links go nowhere, and the artifact gets an origin to keep its storage under (as on iPhone). */
    private val origin = "${id.lowercase()}.artifact.codync.invalid"
    private val fling = GestureDetector(context, object : GestureDetector.SimpleOnGestureListener() {
        override fun onFling(start: MotionEvent?, end: MotionEvent?, velocityX: Float, velocityY: Float): Boolean {
            if (kotlin.math.abs(velocityX) < FLING_SPEED || kotlin.math.abs(velocityX) <= kotlin.math.abs(velocityY)) return false
            onSwipe(if (velocityX < 0) 1 else -1)
            return true
        }
    })

    init {
        settings.javaScriptEnabled = true
        settings.domStorageEnabled = true
        settings.allowFileAccess = false
        settings.allowContentAccess = false
        settings.javaScriptCanOpenWindowsAutomatically = false
        settings.setSupportMultipleWindows(false)
        isVerticalScrollBarEnabled = false
        isHorizontalScrollBarEnabled = false
        if (!interactive) importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val url = request.url
                // In-artifact anchors stay; a tapped link leaves for the browser, an artifact sending itself elsewhere goes nowhere.
                if (url.scheme == "about" || url.host == origin) return false
                if (interactive && request.hasGesture() && url.scheme in LINK_SCHEMES) open(url.toString())
                return true
            }

            override fun onPageFinished(view: WebView, url: String?) {
                shownSlide?.let(::scrollToSlide)
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                gone()
                return true
            }
        }
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        fling.onTouchEvent(event)
        return super.onTouchEvent(event)
    }

    /** Loads `html` unless it's what's shown already (the same version keeps its scroll and state), then shows `slide`. */
    fun show(html: String, slide: Int?) {
        if (shown !== html) {
            shown = html
            shownSlide = null
            loadDataWithBaseURL("https://$origin/", html, "text/html", "UTF-8", null)
        }
        if (slide != null && slide != shownSlide) {
            shownSlide = slide
            scrollToSlide(slide)
        }
    }

    /** A deck's slide is its `#slide-<n>` anchor, or a `[data-slide]` element. */
    private fun scrollToSlide(slide: Int) {
        if (slide <= 0) return
        evaluateJavascript(
            "(function(){var e=document.getElementById('slide-$slide')||document.querySelector('[data-slide=\"$slide\"]');if(e)e.scrollIntoView();})()",
            null,
        )
    }
}

private const val FLING_SPEED = 600f
private val LINK_SCHEMES = listOf("http", "https", "mailto", "tel")
