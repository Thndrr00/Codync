package com.codync.android

/**
 * What a viewer adds to an artifact's own HTML, as the desktop app does in `main/artifacts.ts`: the
 * `window.codyncFetch` bridge that asks the viewer (and the host) for live data, the style that stills the artifact's
 * own animation and transitions, and the watermark label. The artifact keeps its own origin and reaches the host only
 * through these messages.
 */
internal object ArtifactDocument {
    /** The JavaScript object `WebViewCompat.addWebMessageListener` injects into the artifact's page. */
    const val BRIDGE_OBJECT = "CodyncArtifact"

    /** Stops the artifact's own animation and transitions, wherever they were declared (`viewerPreferences`). */
    const val REDUCED_MOTION_STYLE =
        "<style id=\"codync-reduce-motion\">*{animation:none!important;transition:none!important}</style>"

    /**
     * `codyncFetch` posts a request to the viewer, which asks the host (`artifactFetch`) and settles the promise with
     * `__codyncFetchResult`. A form the page posts to itself is passed on the same way. Only the page itself is heard;
     * a frame inside the artifact goes nowhere.
     */
    private val BRIDGE = """<script>(function () {
  if (window.codyncFetch) return;
  var next = 0, waiting = {};
  function post(message) {
    if (window.CodyncArtifact) window.CodyncArtifact.postMessage(JSON.stringify(message));
  }
  window.codyncFetch = function (url, options) {
    options = options || {};
    var requestId = String(++next) + '-' + Math.random().toString(36).slice(2);
    return new Promise(function (resolve, reject) {
      waiting[requestId] = { resolve: resolve, reject: reject };
      post({ type: 'codync:fetch', requestId: requestId, url: String(url),
        method: options.method || 'GET', body: options.body });
      setTimeout(function () {
        if (!waiting[requestId]) return;
        delete waiting[requestId];
        reject(new Error('The request took too long'));
      }, 30000);
    });
  };
  window.__codyncFetchResult = function (data) {
    var pending = waiting[data.requestId];
    if (!pending) return;
    delete waiting[data.requestId];
    if (data.error) pending.reject(new Error(String(data.error)));
    else pending.resolve(data.json !== undefined ? data.json : data.text);
  };
  window.addEventListener('message', function (event) {
    if (event.source !== window) return;
    var data = event.data;
    if (!data || typeof data !== 'object') return;
    if (data.type === 'codync:form') post({ type: 'codync:form', values: data.values });
  });
})();</script>"""

    /**
     * The artifact's HTML with `extras` just inside its `<head>` (or right after the doctype when it has none) and,
     * with a watermark, the corner label just before `</body>` so it draws over the page and into an export.
     */
    fun document(html: String, bridge: Boolean, reducedMotion: Boolean, watermark: String?): String {
        val script = if (bridge && "codyncFetch" !in html) BRIDGE else ""
        val extras = script + if (reducedMotion) REDUCED_MOTION_STYLE else ""
        var output = if (extras.isEmpty()) html else insertAfterHead(extras, html)
        if (!watermark.isNullOrBlank()) output = insertBeforeBody(watermarkMarkup(watermark.trim()), output)
        return output
    }

    /** The fixed corner label: what `watermarkArtifact` stored, drawn by the page whatever its own styles do. */
    private fun watermarkMarkup(text: String): String {
        val escaped = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;")
        val style = ".codync-watermark{position:fixed;right:12px;bottom:12px;z-index:2147483647;" +
            "pointer-events:none;font:500 11px/1.4 ui-sans-serif,-apple-system,\"Segoe UI\",Roboto,Helvetica,Arial,sans-serif;" +
            "letter-spacing:.04em;text-transform:uppercase;color:rgba(0,0,0,.55);background:rgba(255,255,255,.82);" +
            "border-radius:999px;padding:3px 8px;box-shadow:0 1px 4px rgba(0,0,0,.12)}"
        return "<style id=\"codync-watermark-style\">$style</style>" +
            "<div class=\"codync-watermark\" role=\"note\">$escaped</div>"
    }

    private fun insertAfterHead(extras: String, html: String): String {
        val at = Regex("<head[^>]*>", RegexOption.IGNORE_CASE).find(html)
            ?: Regex("<!doctype[^>]*>", RegexOption.IGNORE_CASE).find(html)
            ?: return extras + html
        val end = at.range.last + 1
        return html.substring(0, end) + extras + html.substring(end)
    }

    private fun insertBeforeBody(markup: String, html: String): String {
        val body = Regex("</body\\s*>", RegexOption.IGNORE_CASE).find(html) ?: return html + markup
        return html.substring(0, body.range.first) + markup + html.substring(body.range.first)
    }
}
