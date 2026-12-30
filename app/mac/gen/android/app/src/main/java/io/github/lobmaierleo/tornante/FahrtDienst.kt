package io.github.lobmaierleo.tornante

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat

/** Hält die App während der Fahrt am Laufen, auch hinter anderen Apps. Sonst bliebe der Trainer auf seiner Last stehen. */
class FahrtDienst : Service() {
  private var wach: PowerManager.WakeLock? = null

  override fun onBind(i: Intent?): IBinder? = null

  override fun onStartCommand(i: Intent?, flags: Int, nr: Int): Int {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      getSystemService(NotificationManager::class.java).createNotificationChannel(NotificationChannel("fahrt", getString(R.string.fahrt), NotificationManager.IMPORTANCE_LOW))
    }
    val oeffne = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
    val hinweis = NotificationCompat.Builder(this, "fahrt")
      .setSmallIcon(R.drawable.fahrt).setContentTitle(getString(R.string.fahrt)).setContentIntent(oeffne).setOngoing(true).build()
    try {
      ServiceCompat.startForeground(this, 1, hinweis, if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE else 0)
    } catch (e: Exception) {
      Log.w("Tornante", "Dienst zur Fahrt", e)
      stopSelf()
      return START_NOT_STICKY
    }
    if (wach == null) wach = getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "tornante:fahrt").apply { acquire(12 * 60 * 60 * 1000L) }
    // Nach einem Absturz startet nur der Nutzer die Fahrt wieder.
    return START_NOT_STICKY
  }

  /** Aus der App-Übersicht gewischt. */
  override fun onTaskRemoved(i: Intent?) = Huelle.beende(this)

  override fun onDestroy() {
    wach?.release()
    wach = null
    super.onDestroy()
  }
}
