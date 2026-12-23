package io.github.yanchespenda.ets2panel

import android.annotation.SuppressLint
import android.app.Activity
import android.content.SharedPreferences
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.view.WindowManager
import android.view.inputmethod.InputMethodManager
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import java.io.IOException
import kotlin.concurrent.thread

private const val ADDRESS = "address"
private const val DEFAULT_PORT = ":25800"

/**
 * Shows the panel that ets2-panel serves, full screen and with the screen kept
 * on. The connect screen lies on top of it until the panel has loaded.
 */
class MainActivity : Activity() {
    private lateinit var settings: SharedPreferences
    private lateinit var web: WebView
    private lateinit var connect: View
    private lateinit var status: TextView
    private lateinit var servers: LinearLayout
    private lateinit var search: Button
    private lateinit var input: EditText

    /** What the WebView is loading or showing; null on the connect screen. */
    private var address: String? = null
    private var failed = false

    /** Counts searches, so that an older one stops adding to the list. */
    private var searches = 0

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setContentView(R.layout.main)
        settings = getPreferences(MODE_PRIVATE)
        web = findViewById(R.id.web)
        connect = findViewById(R.id.connect)
        status = findViewById(R.id.status)
        servers = findViewById(R.id.servers)
        search = findViewById(R.id.search)
        input = findViewById(R.id.address)

        web.setBackgroundColor(Color.TRANSPARENT)
        web.webViewClient = Client()
        web.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            textZoom = 100 // the panel has a fixed layout
        }

        search.setOnClickListener { search() }
        findViewById<View>(R.id.go).setOnClickListener { openTyped() }
        input.setOnEditorActionListener { _, _, _ ->
            openTyped()
            true
        }

        settings.getString(ADDRESS, null)?.let { last ->
            input.setText(last)
            open(last)
        }
        search()
    }

    private fun openTyped() {
        val typed = input.text.trim().replace(Regex("^https?://"), "").substringBefore('/')
        if (typed.isNotEmpty()) {
            open(if (':' in typed) typed else typed + DEFAULT_PORT)
        }
    }

    private fun open(address: String) {
        this.address = address
        failed = false
        status.text = getString(R.string.connecting, address)
        web.loadUrl("http://$address/")
    }

    private fun showPanel() {
        settings.edit().putString(ADDRESS, address).apply()
        getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(input.windowToken, 0)
        connect.visibility = View.GONE
        web.requestFocus()
        hideBars()
    }

    private fun showConnect() {
        address = null
        web.loadUrl("about:blank") // leaves the panel, which lets go of its buttons
        connect.visibility = View.VISIBLE
        @Suppress("DEPRECATION")
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_VISIBLE
        search()
    }

    /** The texts are for during the search, and for when it finds nothing. */
    private fun search(
        searching: String = getString(R.string.searching),
        notFound: String = getString(R.string.not_found),
    ) {
        val current = ++searches
        servers.removeAllViews()
        search.isEnabled = false
        if (address == null) status.text = searching
        thread {
            try {
                Discovery.search { found, name ->
                    runOnUiThread { if (current == searches) addServer(found, name) }
                }
            } catch (_: IOException) {
                // No network; shown as nothing found.
            }
            runOnUiThread {
                if (current == searches) {
                    search.isEnabled = true
                    if (address == null && servers.childCount == 0) status.text = notFound
                }
            }
        }
    }

    private fun addServer(found: String, name: String) {
        val button = Button(this)
        button.isAllCaps = false
        button.text = if (name.isEmpty()) found else "$name  ($found)"
        button.setOnClickListener { open(found) }
        servers.addView(button)
        if (address == null) status.setText(R.string.found)
    }

    @Suppress("DEPRECATION") // the replacement needs Android 11
    private fun hideBars() {
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or
            View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
            View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
    }

    override fun onWindowFocusChanged(focused: Boolean) {
        super.onWindowFocusChanged(focused)
        if (focused && connect.visibility != View.VISIBLE) hideBars()
    }

    /** From the panel, back goes to the connect screen; from there, out. */
    @Deprecated("Replaced in Android 13, but this app supports older versions")
    @SuppressLint("GestureBackNavigation")
    override fun onBackPressed() {
        if (connect.visibility == View.VISIBLE) {
            @Suppress("DEPRECATION")
            super.onBackPressed()
        } else {
            showConnect()
        }
    }

    override fun onPause() {
        web.onPause() // the page sees that it is hidden and lets go of its buttons
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        web.onResume()
    }

    override fun onDestroy() {
        web.destroy()
        super.onDestroy()
    }

    private inner class Client : WebViewClient() {
        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) fail()
        }

        override fun onReceivedHttpError(view: WebView, request: WebResourceRequest, response: WebResourceResponse) {
            if (request.isForMainFrame) fail()
        }

        private fun fail() {
            val tried = address ?: return
            failed = true
            val message = getString(R.string.failed, tried)
            showConnect()
            search(message, message)
        }

        override fun onPageFinished(view: WebView, url: String) {
            if (address != null && !failed && url == "http://$address/") showPanel()
        }

        /** The panel is a single page; nothing else may open in here. */
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) = true
    }
}
