package io.github.yanchespenda.ets2panel;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.IOException;

/**
 * Shows the panel that ets2-panel serves, full screen and with the screen kept
 * on. The connect screen lies on top of it until the panel has loaded.
 */
public final class MainActivity extends Activity {
    private static final String ADDRESS = "address";
    private static final String DEFAULT_PORT = ":25800";

    private SharedPreferences settings;
    private WebView web;
    private View connect;
    private TextView status;
    private LinearLayout servers;
    private Button search;
    private EditText input;

    /** What the WebView is loading or showing; null on the connect screen. */
    private String address;
    private boolean failed;
    /** Counts searches, so that an older one stops adding to the list. */
    private int searches;

    @Override
    @SuppressLint("SetJavaScriptEnabled")
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        setContentView(R.layout.main);
        settings = getPreferences(MODE_PRIVATE);
        web = findViewById(R.id.web);
        connect = findViewById(R.id.connect);
        status = findViewById(R.id.status);
        servers = findViewById(R.id.servers);
        search = findViewById(R.id.search);
        input = findViewById(R.id.address);

        web.setBackgroundColor(Color.TRANSPARENT);
        web.setWebViewClient(new Client());
        WebSettings page = web.getSettings();
        page.setJavaScriptEnabled(true);
        page.setDomStorageEnabled(true);
        page.setTextZoom(100); // the panel has a fixed layout

        search.setOnClickListener(view -> search());
        findViewById(R.id.go).setOnClickListener(view -> openTyped());
        input.setOnEditorActionListener((view, action, event) -> {
            openTyped();
            return true;
        });

        String last = settings.getString(ADDRESS, null);
        if (last != null) {
            input.setText(last);
            open(last);
        }
        search();
    }

    private void openTyped() {
        String typed = input.getText().toString().trim().replaceFirst("^https?://", "").replaceFirst("/.*$", "");
        if (!typed.isEmpty()) {
            open(typed.contains(":") ? typed : typed + DEFAULT_PORT);
        }
    }

    private void open(String address) {
        this.address = address;
        failed = false;
        status.setText(getString(R.string.connecting, address));
        web.loadUrl("http://" + address + "/");
    }

    private void showPanel() {
        settings.edit().putString(ADDRESS, address).apply();
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(input.getWindowToken(), 0);
        connect.setVisibility(View.GONE);
        web.requestFocus();
        hideBars();
    }

    private void showConnect() {
        address = null;
        web.loadUrl("about:blank"); // leaves the panel, which lets go of its buttons
        connect.setVisibility(View.VISIBLE);
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_VISIBLE);
        search();
    }

    private void search() {
        search(getString(R.string.searching), getString(R.string.not_found));
    }

    /** The texts are for during the search, and for when it finds nothing. */
    private void search(String searching, String notFound) {
        int current = ++searches;
        servers.removeAllViews();
        search.setEnabled(false);
        if (address == null) {
            status.setText(searching);
        }
        new Thread(() -> {
            try {
                Discovery.search((found, name) -> runOnUiThread(() -> {
                    if (current == searches) {
                        addServer(found, name);
                    }
                }));
            } catch (IOException e) {
                // No network; shown as nothing found.
            }
            runOnUiThread(() -> {
                if (current != searches) {
                    return;
                }
                search.setEnabled(true);
                if (address == null && servers.getChildCount() == 0) {
                    status.setText(notFound);
                }
            });
        }).start();
    }

    private void addServer(String found, String name) {
        Button button = new Button(this);
        button.setAllCaps(false);
        button.setText(name.isEmpty() ? found : name + "  (" + found + ")");
        button.setOnClickListener(view -> open(found));
        servers.addView(button);
        if (address == null) {
            status.setText(R.string.found);
        }
    }

    private void hideBars() {
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused && connect.getVisibility() != View.VISIBLE) {
            hideBars();
        }
    }

    /** From the panel, back goes to the connect screen; from there, out. */
    @Override
    @SuppressLint("GestureBackNavigation")
    public void onBackPressed() {
        if (connect.getVisibility() == View.VISIBLE) {
            super.onBackPressed();
        } else {
            showConnect();
        }
    }

    @Override
    protected void onPause() {
        web.onPause(); // the page sees that it is hidden and lets go of its buttons
        super.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
    }

    @Override
    protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }

    private final class Client extends WebViewClient {
        @Override
        public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
            if (request.isForMainFrame()) {
                fail();
            }
        }

        @Override
        public void onReceivedHttpError(WebView view, WebResourceRequest request, WebResourceResponse response) {
            if (request.isForMainFrame()) {
                fail();
            }
        }

        private void fail() {
            if (address != null) {
                failed = true;
                String message = getString(R.string.failed, address);
                showConnect();
                search(message, message);
            }
        }

        @Override
        public void onPageFinished(WebView view, String url) {
            if (address != null && !failed && url.equals("http://" + address + "/")) {
                showPanel();
            }
        }

        /** The panel is a single page; nothing else may open in here. */
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            return true;
        }
    }
}
