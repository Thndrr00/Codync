package com.codync.android

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.webkit.CookieManager
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import com.codync.android.core.displayHost
import com.codync.android.core.isLoopbackService
import com.codync.android.design.BackButton
import com.codync.android.design.ChoicePicker
import com.codync.android.design.IconButton
import com.codync.android.design.LocalDismissModal
import com.codync.android.design.PageHeader
import com.codync.android.design.Palette
import com.codync.android.design.ScreenHeader
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Type
import com.codync.android.design.tr

/**
 * A service's own page inside Codync (iOS `ServiceBrowser`). The app's web view keeps the service
 * signed in across Codync's screens; its own account signs in with the phone's browser, which is a
 * session of its own. Editing the address stays on the computer.
 */
@SuppressLint("SetJavaScriptEnabled")
@Composable
internal fun ServiceBrowser(service: ServiceEntry, openInBrowser: (String) -> Unit) {
    val context = LocalContext.current
    var session by remember(service.id) { mutableStateOf(context.serviceSession(service.id)) }
    var web by remember(service.id) { mutableStateOf<WebView?>(null) }
    var canGoBack by remember(service.id) { mutableStateOf(false) }
    var failure by remember(service.id) { mutableStateOf<String?>(null) }
    var loading by remember(service.id) { mutableStateOf(false) }
    val dismiss = LocalDismissModal.current
    // Back closes the sheet when the page has not gone anywhere, as the system back would.
    BackHandler {
        if (canGoBack) web?.goBack() else dismiss()
    }
    val address = service.url ?: service.defaultUrl
    val actions: @Composable RowScope.() -> Unit = {
        ChoicePicker(session, listOf("app" to tr("Codync's"), "own" to tr("Its own")), {
            session = it
            context.keepServiceSession(service.id, it)
        }, label = tr("Session"))
        // The failure banner and the own-session page carry their own way to reload.
        if (failure == null && session == "app" && address != null) {
            IconButton("Reload", "arrow.clockwise") { web?.reload() }
        }
        IconButton("Open in browser", "safari") { address?.let(openInBrowser) }
    }
    Column(Modifier.fillMaxSize()) {
        // As `PageHeader`: the close on the sheet's first page, back (and the close) once it has gone somewhere.
        if (canGoBack) {
            ScreenHeader(
                leading = { BackButton { web?.goBack() } },
                title = {
                    Text(service.name, style = Type.body.semibold, color = Palette.text,
                        maxLines = 1, overflow = TextOverflow.Ellipsis)
                },
                trailing = {
                    actions()
                    IconButton("Close", "xmark", action = dismiss)
                },
            )
        } else {
            PageHeader(service.name, trailing = actions)
        }
        Text(
            if (session == "app") tr("The session Codync already has: a service signed in here stays signed in.")
            else tr("Its own account signs in with the phone's browser, a session apart from the app's."),
            style = Type.caption,
            color = Palette.secondary,
            modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
        )
        failure?.let { message ->
            Text(message, style = Type.footnote, color = Palette.danger,
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp))
        }
        if (session == "own" && isLoopbackService(address)) {
            Text(
                tr("This opens on the computer; a phone cannot reach 127.0.0.1."),
                style = Type.caption,
                color = Palette.tertiary,
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
            )
        }
        when {
            address == null -> Text(
                tr("This service has no address yet. Add it in Settings, Services, on the computer."),
                style = Type.body,
                color = Palette.secondary,
                modifier = Modifier.padding(20.dp),
            )
            session == "own" -> Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(displayHost(address) ?: address, style = Type.body, color = Palette.secondary)
                SecondaryButton(tr("Open in browser")) { openInBrowser(address) }
            }
            else -> {
                if (loading) {
                    Spinner(modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp))
                }
                if (failure != null) {
                    SecondaryButton(tr("Try again")) { failure = null; loading = true; web?.reload() }
                }
                key(address) {
                    AndroidView(modifier = Modifier.fillMaxWidth().weight(1f), factory = { ctx ->
                        WebView(ctx).apply {
                            settings.javaScriptEnabled = true
                            settings.domStorageEnabled = true
                            settings.allowFileAccess = false
                            settings.allowContentAccess = false
                            settings.setSupportMultipleWindows(false)
                            CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)
                            webViewClient = object : WebViewClient() {
                                override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
                                    loading = true
                                    failure = null
                                }

                                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                                    val target = request.url
                                    val scheme = target.scheme?.lowercase()
                                    if (scheme == "http" || scheme == "https" || scheme == "about") return false
                                    // Mail and phone links only: another app's scheme goes nowhere.
                                    if (scheme == "mailto" || scheme == "tel") {
                                        runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, target)) }
                                    }
                                    return true
                                }

                                override fun onPageFinished(view: WebView, url: String) {
                                    canGoBack = view.canGoBack
                                    failure = null
                                    loading = false
                                }

                                override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
                                    if (request.isForMainFrame) {
                                        failure = error.description?.toString()
                                        loading = false
                                    }
                                }
                            }
                            web = this
                            loading = true
                            loadUrl(address)
                        }
                    }, onReset = null, onRelease = { view -> if (web === view) web = null; view.destroy() })
                }
            }
        }
    }
}

/** The session this phone last chose for the service, or Codync's when nothing valid is kept. */
private fun Context.serviceSession(serviceId: String): String =
    if (servicePreferences().getString("service.session.$serviceId", null) == "own") "own" else "app"

/** Keeps that choice for the service, so the next open starts with it. */
private fun Context.keepServiceSession(serviceId: String, session: String) {
    servicePreferences().edit().putString("service.session.$serviceId", session).apply()
}

private fun Context.servicePreferences() =
    getSharedPreferences(SERVICES_PREFERENCES, Context.MODE_PRIVATE)

private const val SERVICES_PREFERENCES = "codync-services"
