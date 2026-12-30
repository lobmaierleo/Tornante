package io.github.lobmaierleo.tornante

import android.Manifest.permission.ACCESS_FINE_LOCATION
import android.Manifest.permission.BLUETOOTH_CONNECT
import android.Manifest.permission.BLUETOOTH_SCAN
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.os.Build
import android.os.Process
import android.util.Log
import android.view.WindowManager
import androidx.core.content.ContextCompat
import java.lang.ref.WeakReference

/** Die Android-Seite zu `src/android.rs`. */
object Huelle {
  private var fenster = WeakReference<MainActivity>(null)
  private lateinit var app: Context
  private var endet = false

  @JvmStatic private external fun bereite()
  @JvmStatic private external fun erlaubt(ja: Boolean)
  @JvmStatic private external fun funkwechsel(an: Boolean)
  @JvmStatic private external fun ende()

  fun verbinde(a: MainActivity) {
    fenster = WeakReference(a)
    if (::app.isInitialized) return
    app = a.applicationContext
    bereite()
    ContextCompat.registerReceiver(app, object : BroadcastReceiver() {
      override fun onReceive(c: Context, i: Intent) {
        when (i.getIntExtra(BluetoothAdapter.EXTRA_STATE, BluetoothAdapter.ERROR)) {
          BluetoothAdapter.STATE_ON -> funkwechsel(true)
          BluetoothAdapter.STATE_TURNING_OFF, BluetoothAdapter.STATE_OFF -> funkwechsel(false)
        }
      }
    }, IntentFilter(BluetoothAdapter.ACTION_STATE_CHANGED), ContextCompat.RECEIVER_EXPORTED)
  }

  @JvmStatic fun funkt(): Boolean =
    (app.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter?.isEnabled == true

  /** Vor Android 12 hängt die Suche nach Bluetooth-Geräten an der Standorterlaubnis. */
  private val noetig = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) arrayOf(BLUETOOTH_SCAN, BLUETOOTH_CONNECT) else arrayOf(ACCESS_FINE_LOCATION)
  private fun hat() = noetig.all { ContextCompat.checkSelfPermission(app, it) == PackageManager.PERMISSION_GRANTED }

  @JvmStatic fun frage() {
    val a = fenster.get()
    if (hat() || a == null) return erlaubt(hat())
    a.runOnUiThread { a.requestPermissions(noetig) { erlaubt(hat()) } }
  }

  @JvmStatic fun wach(an: Boolean) {
    fenster.get()?.let { a ->
      a.runOnUiThread {
        if (an) a.window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON) else a.window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      }
    }
    val dienst = Intent(app, FahrtDienst::class.java)
    // In der Demo fehlt oft die Erlaubnis für Bluetooth, ohne sie gibt es den Dienst nicht. Dort hängt auch kein Trainer dran.
    try {
      if (!an) app.stopService(dienst) else if (hat()) ContextCompat.startForegroundService(app, dienst)
    } catch (e: Exception) {
      Log.w("Tornante", "Dienst zur Fahrt", e)
    }
  }

  /** Nimmt den Widerstand zurück und beendet dann den Prozess. Der nächste Start beginnt sauber. */
  @Synchronized fun beende(c: Context) {
    if (endet || !::app.isInitialized) return
    endet = true
    Thread {
      ende()
      c.stopService(Intent(c, FahrtDienst::class.java))
      Process.killProcess(Process.myPid())
    }.start()
  }
}
