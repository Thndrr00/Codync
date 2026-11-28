package com.codync.android

import android.annotation.SuppressLint
import android.content.Context
import android.os.Handler
import android.os.Looper
import android.view.GestureDetector
import android.view.MotionEvent
import android.view.View
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.viewinterop.AndroidView
import androidx.webkit.WebMessageCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import com.codync.android.core.ArtifactFetchAnswer
import com.codync.android.core.WireJson
import com.codync.android.core.artifactLinkId
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener

/**
 * Artifact `id`'s HTML in a web view of its own: scripts on, no bridge into the app, no files, and an origin of its own,
 * so what it keeps (a tracker's ticks) stays its own. In the viewer (`interactive`) a link the user taps opens in the
 * system browser; the card's preview follows none and is hidden from TalkBack. `slide` scrolls a deck to that slide, and
 * `swipe` follows a sideways fling. `gone`: the artifact crashed its renderer, so this view can't be used again and the
 * caller drops it.
 */
@Composable internal fun ArtifactWebView(id: String, html: String, interactive: Boolean, gone: () -> Unit, modifier: Modifier = Modifier,
                                         slide: Int? = null, swipe: ((Int) -> Unit)? = null,
                                         tweaks: List<ArtifactTweak> = emptyList(),
                                         reducedMotion: Boolean = false,
                                         watermark: String? = null,
                                         onTweaks: (List<ArtifactTweak>) -> Unit = {},
                                         onOpenArtifact: ((String) -> Unit)? = null,
                                         onFetch: (suspend (String, String?, JsonElement?) -> ArtifactFetchAnswer)? = null,
                                         onForm: ((JsonObject) -> Unit)? = null,
                                         onError: ((String) -> Unit)? = null,
                                         onView: ((WebView) -> Unit)? = null) {
    val context = LocalContext.current
    val links = LocalUriHandler.current
    val scope = rememberCoroutineScope()
    val onGone by rememberUpdatedState(gone)
    val onSwipe by rememberUpdatedState(swipe)
    val onManifest by rememberUpdatedState(onTweaks)
    val onLink by rememberUpdatedState(onOpenArtifact)
    val onReady by rememberUpdatedState(onView)
    val onFetchNow by rememberUpdatedState(onFetch)
    val onFormNow by rememberUpdatedState(onForm)
    val onErrorNow by rememberUpdatedState(onError)
    val view = remember(id) {
        ArtifactView(context, id, interactive, scope,
            { url -> runCatching { links.openUri(url) } }, { onGone() },
            { step -> onSwipe?.invoke(step) }, { list -> onManifest(list) }, { artifact -> onLink?.invoke(artifact) },
            { url, method, body ->
                onFetchNow?.invoke(url, method, body)
                    ?: throw IllegalStateException("This artifact can't load live data here.")
            },
            { values -> onFormNow?.invoke(values) }, { message -> onErrorNow?.invoke(message) })
    }
    LaunchedEffect(view) { onReady?.invoke(view) }
    AndroidView({ view }, modifier, onRelease = ArtifactView::destroy,
        update = { it.show(html, slide, tweaks, reducedMotion, watermark) })
}

@SuppressLint("SetJavaScriptEnabled", "ViewConstructor")
private class ArtifactView(
    context: Context,
    id: String,
    private val interactive: Boolean,
    private val scope: CoroutineScope,
    open: (String) -> Unit,
    gone: () -> Unit,
    private val onSwipe: (Int) -> Unit,
    private val onTweaks: (List<ArtifactTweak>) -> Unit,
    private val onOpenArtifact: (String) -> Unit,
    private val onFetch: suspend (String, String?, JsonElement?) -> ArtifactFetchAnswer,
    private val onForm: (JsonObject) -> Unit,
    private val onError: (String) -> Unit,
) : WebView(context) {
    private var shown: String? = null
    private var shownExtras: String? = null
    private var shownSlide: Int? = null
    private var loaded = false
    private var tweaksToken = 0
    private var pendingTweaks: List<ArtifactTweak> = emptyList()
    /** What each tweak's value was when it last went into the artifact, so unchanged ones aren't sent again. */
    private val applied = mutableMapOf<String, String>()
    private val retries = Handler(Looper.getMainLooper())
    /** Never resolves: relative links go nowhere, and the artifact gets an origin to keep its storage under (as on iPhone). */
    private val origin = "${id.lowercase()}.artifact.codync.invalid"
    private val fling = GestureDetector(context, object : GestureDetector.SimpleOnGestureListener() {
        override fun onFling(start: MotionEvent?, end: MotionEvent, velocityX: Float, velocityY: Float): Boolean {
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
                // A link inside an artifact to another artifact moves the viewer to it, in its own chat.
                artifactLinkId(url.toString())?.let { target ->
                    if (interactive && request.hasGesture()) onOpenArtifact(target)
                    return true
                }
                // In-artifact anchors stay; a tapped link leaves for the browser, an artifact sending itself elsewhere goes nowhere.
                if (url.scheme == "about" || url.host == origin) return false
                if (interactive && request.hasGesture() && url.scheme in LINK_SCHEMES) open(url.toString())
                return true
            }

            override fun onPageFinished(view: WebView, url: String?) {
                loaded = true
                shownSlide?.let(::scrollToSlide)
                if (interactive) {
                    readTweaks()
                    applyTweaks(pendingTweaks)
                }
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                gone()
                return true
            }
        }
        // A card is still and answers nothing; only the viewer's page reaches the app.
        if (interactive) installBridge()
    }

    /** The viewer's bridge: a live-data request or a form the artifact posted. */
    private fun installBridge() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) {
            post { onError("Update Android System WebView to use live artifact data.") }
            return
        }
        WebViewCompat.addWebMessageListener(this, ArtifactDocument.BRIDGE_OBJECT, setOf("https://$origin")) { _, message, _, mainFrame, _ ->
            if (!mainFrame || message.type != WebMessageCompat.TYPE_STRING) return@addWebMessageListener
            handle(message.data ?: return@addWebMessageListener)
        }
    }

    private fun handle(json: String) {
        val body = runCatching { JSONObject(json) }.getOrNull() ?: return
        when (body.optString("type")) {
            "codync:fetch" -> fetch(body)
            "codync:form" -> form(body)
        }
    }

    /** Asks the host for the artifact's URL (`artifactFetch`) and posts the answer back into the page. */
    private fun fetch(body: JSONObject) {
        val requestId = body.optString("requestId")
        if (requestId.isEmpty()) return
        val url = body.optString("url")
        val method = body.optString("method").takeIf { it.isNotEmpty() }
        val rawBody = body.opt("body")
        val payload = if (rawBody == null || rawBody == JSONObject.NULL) null else element(rawBody)
        scope.launch {
            try {
                val answer = onFetch(url, method, payload)
                deliver(buildJsonObject {
                    put("requestId", requestId)
                    put("status", answer.status)
                    put("contentType", answer.contentType)
                    put("bytes", answer.bytes)
                    answer.json?.let { put("json", it) }
                    answer.text?.let { put("text", it) }
                })
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                deliver(buildJsonObject {
                    put("requestId", requestId)
                    put("error", error.message ?: "The request failed.")
                })
            }
        }
    }

    /** The artifact's form values: one flat object of text, numbers, booleans or null, sent as the user's message. */
    private fun form(body: JSONObject) {
        val raw = body.opt("values") as? JSONObject
        if (raw == null || raw.length() == 0) {
            onError("The form sent no values")
            return
        }
        val values = runCatching { WireJson.parseToJsonElement(raw.toString()).jsonObject }.getOrNull()
        if (values == null) {
            onError("The form sent a value this app can't send")
            return
        }
        onForm(values)
    }

    private fun element(value: Any): JsonElement? = runCatching {
        when (value) {
            is JSONObject -> WireJson.parseToJsonElement(value.toString())
            is JSONArray -> WireJson.parseToJsonElement(value.toString())
            is String -> JsonPrimitive(value)
            is Boolean -> JsonPrimitive(value)
            is Number -> JsonPrimitive(value)
            else -> null
        }
    }.getOrNull()

    /** Settles the page's promise: `{status, contentType, bytes, json? | text?}`, or a one-sentence error. */
    private fun deliver(payload: JsonObject) {
        evaluateJavascript("window.__codyncFetchResult($payload)", null)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        fling.onTouchEvent(event)
        return super.onTouchEvent(event)
    }

    /** Loads `html` unless it's what's shown already (the same version keeps its scroll and state), then shows `slide`. */
    fun show(html: String, slide: Int?, tweaks: List<ArtifactTweak>, reducedMotion: Boolean, watermark: String?) {
        pendingTweaks = tweaks
        // A changed motion choice or watermark is a different document, as a new version is.
        val extras = "${reducedMotion}:${watermark ?: ""}"
        if (shown !== html || shownExtras != extras) {
            shown = html
            shownExtras = extras
            shownSlide = null
            loaded = false
            tweaksToken += 1
            applied.clear()
            val text = ArtifactDocument.document(html, bridge = interactive, reducedMotion = reducedMotion, watermark = watermark)
            loadDataWithBaseURL("https://$origin/", text, "text/html", "UTF-8", null)
        }
        if (slide != null && slide != shownSlide) {
            shownSlide = slide
            scrollToSlide(slide)
        }
        if (loaded && interactive) applyTweaks(tweaks)
    }

    /** Reads the artifact's `window.codyncTweaks`, retrying while its scripts settle, and reports it once. */
    private fun readTweaks(attempts: Int = 12, token: Int = tweaksToken) {
        evaluateJavascript("window.codyncTweaks ? JSON.stringify(window.codyncTweaks) : 'null'") { result ->
            if (token != tweaksToken) return@evaluateJavascript
            val json = runCatching { JSONTokener(result).nextValue() as? String }.getOrNull()
            val list = parseTweaks(json)
            when {
                list.isNotEmpty() -> {
                    // The artifact already shows these values: they don't go back into it.
                    for (tweak in list) applied[tweak.id] = fingerprint(tweak.value)
                    onTweaks(list)
                }
                attempts > 1 -> retries.postDelayed({ readTweaks(attempts - 1, token) }, 250)
            }
        }
    }

    /** Posts each tweak whose value changed into the artifact (`{type: "codync:tweak", id, value}`), no reload. */
    private fun applyTweaks(tweaks: List<ArtifactTweak>) {
        if (!loaded) return
        for (tweak in tweaks) {
            val value = fingerprint(tweak.value)
            if (applied[tweak.id] == value) continue
            applied[tweak.id] = value
            val payload = buildJsonObject {
                put("type", JsonPrimitive("codync:tweak"))
                put("id", JsonPrimitive(tweak.id))
                put("value", tweak.value)
            }
            evaluateJavascript("window.postMessage($payload, '*')", null)
        }
    }

    private fun fingerprint(value: kotlinx.serialization.json.JsonElement): String = value.toString()

    override fun onDetachedFromWindow() {
        retries.removeCallbacksAndMessages(null)
        super.onDetachedFromWindow()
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
