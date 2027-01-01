package io.github.lobmaierleo.tornante

import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  // „Zurück“ gehört der Oberfläche: Dialog zu, eine Seite zurück, zuletzt App in den Hintergrund.
  override val handleBackNavigation = false

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    Huelle.verbinde(this)
  }

  override fun onWebViewCreate(webView: WebView) {
    // Fernseher melden nur 960 Punkte Breite. Mit „viewport“ aus der Oberfläche passt alles wie auf dem Rechner.
    if (packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK)) {
      webView.settings.useWideViewPort = true
      webView.settings.loadWithOverviewMode = true
      webView.settings.userAgentString += " TornanteTV"
      webView.isFocusableInTouchMode = true
      webView.requestFocus()
    }
    webView.setBackgroundColor(Color.TRANSPARENT)
    // Große Systemschrift gilt auch hier, aber nur so weit, wie die Fahrt noch auf kleine Handys passt. Hineinzoomen ist aus.
    webView.settings.textZoom = webView.settings.textZoom.coerceAtMost(115)
    webView.settings.setSupportZoom(false)
    // Kamera, Statusleiste und Gestenbalken verdecken nichts.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { v, raender ->
      val r = raender.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(r.left, r.top, r.right, r.bottom)
      WindowInsetsCompat.CONSUMED
    }
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        webView.evaluateJavascript("!!window.tornanteZurueck?.()") { getan -> if (getan != "true") moveTaskToBack(true) }
      }
    })
  }

  override fun onDestroy() {
    // Vor super: Danach gibt es die Oberfläche nicht mehr, der Kern läuft aber noch.
    if (isFinishing) Huelle.beende(this)
    super.onDestroy()
  }
}
