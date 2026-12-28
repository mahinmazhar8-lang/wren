package app.wren.mobile

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder

/**
 * Keeps Android from pausing the app while a video is being made, so people can leave and come back.
 * A "short service" may run for three minutes, plenty for a lesson video. If a longer one runs out,
 * the video simply goes on when the app is opened again.
 */
class FilmService : Service() {
  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val n = note(this, WORKING, "Making your video", intent?.getStringExtra("name") ?: "").setOngoing(true).setProgress(0, 0, true).build()
    try {
      if (Build.VERSION.SDK_INT >= 34) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_SHORT_SERVICE) else startForeground(1, n)
    } catch (_: Exception) {
      stopSelf()
    }
    // Android stops the whole app if a service is ended before it has shown its notification,
    // so a video that is over already ends it from here.
    up = true
    if (!wanted) stopSelf()
    return START_NOT_STICKY
  }

  override fun onDestroy() {
    up = false
    super.onDestroy()
  }

  override fun onTimeout(startId: Int) = stopSelf()

  companion object {
    private const val WORKING = "working"
    private const val READY = "ready"

    // both are only touched on the main thread
    private var wanted = false
    private var up = false

    private fun note(c: Context, channel: String, title: String, text: String): Notification.Builder {
      val m = c.getSystemService(NotificationManager::class.java)
      m.createNotificationChannel(
        if (channel == WORKING) NotificationChannel(WORKING, "Making a video", NotificationManager.IMPORTANCE_LOW)
        else NotificationChannel(READY, "Video ready", NotificationManager.IMPORTANCE_DEFAULT)
      )
      val open = PendingIntent.getActivity(c, 0, Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP), PendingIntent.FLAG_IMMUTABLE)
      return Notification.Builder(c, channel).setSmallIcon(R.drawable.ic_wren).setColor(0xff0f6157.toInt()).setContentTitle(title).setContentText(text).setContentIntent(open)
    }

    fun start(c: Context, name: String) {
      wanted = true
      try {
        c.startForegroundService(Intent(c, FilmService::class.java).putExtra("name", name))
      } catch (_: Exception) { /* not allowed right now: the video is still made while the app is open */ }
    }

    fun stop(c: Context) {
      wanted = false
      if (up) c.stopService(Intent(c, FilmService::class.java))
    }

    fun ready(c: Context, id: Int, name: String) {
      c.getSystemService(NotificationManager::class.java).notify(1000 + id, note(c, READY, "Your video is ready", name).setAutoCancel(true).build())
    }
  }
}
