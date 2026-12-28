package app.wren.mobile

import android.Manifest
import android.app.Activity
import android.content.ClipData
import android.content.ContentValues
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.view.WindowManager
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import androidx.core.view.WindowCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.PermissionState
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import kotlin.concurrent.thread

@InvokeArg
class FileArg { lateinit var file: String; var kind: String = "image" }

@InvokeArg
class BarsArg { var dark: Boolean = false }

@InvokeArg
class FilmArg { var on: Boolean = false; var id: Int = 0; var name: String? = null; var ok: Boolean = false }

@InvokeArg
class AwakeArg { var on: Boolean = false }

@InvokeArg
class LineArg { lateinit var text: String; var pitch: Float = 1f; var rate: Float = 1f; lateinit var path: String }

@InvokeArg
class SayArg { lateinit var text: String; var style: String = "normal" }

@InvokeArg
class ListenArg { lateinit var onPart: Channel
  var language: String = ""
}

@InvokeArg
class CardArg { var on: Boolean = false; var x: Float = 0f; var y: Float = 0f; var width: Int = 320 }

@InvokeArg
class PhotoArg { lateinit var data: String }

/** The few things a web page can't do on Android by itself. */
@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.RECORD_AUDIO], alias = "mic")])
class WrenPlugin(private val activity: Activity) : Plugin(activity) {

  override fun load(webView: WebView) {
    super.load(webView)
    // Show the app's own ground colour, not a white flash, while the page starts.
    webView.setBackgroundColor(Color.TRANSPARENT)
    ads = Ads(activity, webView)
  }

  private var ads: Ads? = null
  private var films = 0
  @Volatile private var front = true

  override fun onResume() { super.onResume(); front = true }
  override fun onPause() { super.onPause(); front = false }

  /** A video starts or ends. Called from Rust, so it works while the page is asleep. */
  @Command
  fun film(invoke: Invoke) {
    val a = invoke.parseArgs(FilmArg::class.java)
    val c = activity.applicationContext
    activity.runOnUiThread {
      if (a.on) {
        films++
        if (android.os.Build.VERSION.SDK_INT >= 33 && front && c.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED)
          activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 71)
        FilmService.start(c, a.name ?: "")
      } else {
        films = maxOf(0, films - 1)
        if (films == 0) FilmService.stop(c)
        if (a.ok && !front) FilmService.ready(c, a.id, a.name ?: "")
      }
      invoke.resolve()
    }
  }
  private val voice by lazy { Voice(activity.applicationContext) }

  /** Records a line for a video. Called from Rust, on its own thread. */
  @Command
  fun recordLine(invoke: Invoke) {
    val a = invoke.parseArgs(LineArg::class.java)
    thread { invoke.resolve(JSObject().put("ok", try { voice.record(a.text, a.pitch, a.rate, File(a.path)) } catch (e: Exception) { false })) }
  }

  @Command
  fun say(invoke: Invoke) {
    val a = invoke.parseArgs(SayArg::class.java)
    thread {
      voice.say(a.text, a.style) { ok -> if (ok) invoke.resolve() else invoke.resolve() }
    }
  }

  @Command
  fun hush(invoke: Invoke) {
    thread { voice.hush() }
    invoke.resolve()
  }

  @Command
  fun listen(invoke: Invoke) {
    if (getPermissionState("mic") != PermissionState.GRANTED) return requestPermissionForAlias("mic", invoke, "micAnswer")
    startListening(invoke)
  }

  @PermissionCallback
  fun micAnswer(invoke: Invoke) {
    if (getPermissionState("mic") == PermissionState.GRANTED) startListening(invoke)
    else invoke.reject("Wren needs the microphone to listen. You can allow it in the phone’s app settings.")
  }

  private fun startListening(invoke: Invoke) {
    val a = invoke.parseArgs(ListenArg::class.java)
    val part = a.onPart
    voice.listen(a.language, { part.send(JSObject().put("text", it)) }) { text, problem ->
      if (text != null) invoke.resolve(JSObject().put("text", text)) else invoke.reject(problem ?: "I couldn’t hear that.")
    }
  }

  @Command
  fun listenStop(invoke: Invoke) {
    voice.stopListening()
    invoke.resolve()
  }

  @Command
  fun readPhoto(invoke: Invoke) {
    val data = invoke.parseArgs(PhotoArg::class.java).data
    thread {
      try {
        Reader.read(data) { text, problem -> if (text != null) invoke.resolve(JSObject().put("text", text)) else invoke.reject(problem ?: "The photo could not be read.") }
      } catch (e: Exception) {
        invoke.reject("The photo could not be read.")
      }
    }
  }

  /** Consent and set-up. Answers with whether Settings should offer "Ad privacy choices". */
  @Command
  fun adsStart(invoke: Invoke) = activity.runOnUiThread {
    ads?.start { choices -> invoke.resolve(JSObject().put("choices", choices)) } ?: invoke.reject("Ads are not available.")
  }

  @Command
  fun adsShow(invoke: Invoke) {
    val on = invoke.parseArgs(AwakeArg::class.java).on
    activity.runOnUiThread {
      ads?.show(on)
      invoke.resolve()
    }
  }

  @Command
  fun adsCard(invoke: Invoke) {
    val a = invoke.parseArgs(CardArg::class.java)
    activity.runOnUiThread { ads?.loadCard(a.width) { h -> invoke.resolve(JSObject().put("height", h)) } ?: invoke.resolve(JSObject().put("height", 0)) }
  }

  @Command
  fun adsPlace(invoke: Invoke) {
    val a = invoke.parseArgs(CardArg::class.java)
    activity.runOnUiThread {
      ads?.placeCard(a.on, a.x, a.y)
      invoke.resolve()
    }
  }

  @Command
  fun adsPrivacy(invoke: Invoke) = activity.runOnUiThread {
    ads?.privacy { problem -> if (problem == null) invoke.resolve() else invoke.reject("The choices could not be opened. Check your connection.") }
      ?: invoke.reject("Ads are not available.")
  }

  override fun onPause(activity: AppCompatActivity) { ads?.pause() }

  override fun onResume(activity: AppCompatActivity) { ads?.resume() }

  override fun onDestroy(activity: AppCompatActivity) {
    ads?.clear()
    ads?.dropCard()
    voice.close()
  }

  override fun onConfigurationChanged(newConfig: Configuration) { ads?.turned() }

  private fun source(a: FileArg): File {
    val name = a.file
    require(name.isNotEmpty() && name.all { it.isLetterOrDigit() || it == '-' || it == '.' } && !name.contains("..")) { "bad name" }
    return File(File(activity.dataDir, if (a.kind == "pdf") "files" else "images"), name)
  }

  /** The name people see: "12-packing-list.pdf" becomes "packing-list.pdf". */
  private fun niceName(a: FileArg) = if (a.kind == "image") "wren-${a.file}" else a.file.replace(Regex("^\\d+-"), "")

  private fun mime(a: FileArg) = when (a.kind) {
    "pdf" -> "application/pdf"
    "video" -> "video/mp4"
    "slides" -> "application/vnd.openxmlformats-officedocument.presentationml.presentation"
    else -> "image/png"
  }

  @Command
  fun saveFile(invoke: Invoke) {
    try {
      val a = invoke.parseArgs(FileArg::class.java)
      val src = source(a)
      if (Build.VERSION.SDK_INT < 29) {
        // Android 9 would need a storage permission; the share menu can save without one.
        activity.startActivity(Intent.createChooser(send(a, src), null))
        return invoke.resolve()
      }
      val movie = a.kind == "video"
      val doc = !movie && a.kind != "image"
      val values = ContentValues().apply {
        put(MediaStore.MediaColumns.DISPLAY_NAME, niceName(a))
        put(MediaStore.MediaColumns.MIME_TYPE, mime(a))
        put(MediaStore.MediaColumns.RELATIVE_PATH, if (doc) Environment.DIRECTORY_DOWNLOADS else (if (movie) Environment.DIRECTORY_MOVIES else Environment.DIRECTORY_PICTURES) + "/Wren")
        put(MediaStore.MediaColumns.IS_PENDING, 1)
      }
      val r = activity.contentResolver
      val into = if (doc) MediaStore.Downloads.EXTERNAL_CONTENT_URI else if (movie) MediaStore.Video.Media.EXTERNAL_CONTENT_URI else MediaStore.Images.Media.EXTERNAL_CONTENT_URI
      val uri = r.insert(into, values) ?: throw IllegalStateException("no storage")
      r.openOutputStream(uri)!!.use { out -> src.inputStream().use { it.copyTo(out) } }
      r.update(uri, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject("It could not be saved.")
    }
  }

  @Command
  fun shareFile(invoke: Invoke) {
    try {
      val a = invoke.parseArgs(FileArg::class.java)
      activity.startActivity(Intent.createChooser(send(a, source(a)), null))
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject("It could not be shared.")
    }
  }

  @Command
  fun openFile(invoke: Invoke) {
    try {
      val a = invoke.parseArgs(FileArg::class.java)
      val view = Intent(Intent.ACTION_VIEW).setDataAndType(expose(a, source(a)), mime(a)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      activity.startActivity(Intent.createChooser(view, null))
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject("It could not be opened. Try Share instead.")
    }
  }

  /** Copies the file to a place other apps may read, and nothing else. */
  private fun expose(a: FileArg, src: File): Uri {
    val dir = File(activity.cacheDir, "share").apply { deleteRecursively(); mkdirs() }
    return FileProvider.getUriForFile(activity, activity.packageName + ".fileprovider", src.copyTo(File(dir, niceName(a)), overwrite = true))
  }

  private fun send(a: FileArg, src: File): Intent {
    val uri = expose(a, src)
    return Intent(Intent.ACTION_SEND).setType(mime(a)).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      .apply { clipData = ClipData.newRawUri("", uri) }
  }

  /** Unpacks the built-in chat model, which the engine needs as a plain file. */
  @Command
  fun starter(invoke: Invoke) {
    // the small download comes without the chat model; the app fetches it later
    if (activity.assets.list("")?.contains("starter.gguf") != true) return invoke.resolve()
    thread {
      try {
        val out = File(File(activity.dataDir, "models").apply { mkdirs() }, "starter.gguf")
        if (!out.exists()) {
          val part = File(out.path + ".tmp")
          activity.assets.open("starter.gguf").use { i -> part.outputStream().use { i.copyTo(it, 1 shl 20) } }
          if (!part.renameTo(out)) throw IllegalStateException("rename")
        }
        invoke.resolve()
      } catch (e: Exception) {
        invoke.reject("Wren could not unpack its chat model. There may not be enough free space.")
      }
    }
  }

  /** Matches the status and navigation bars to the app's light or dark look. */
  @Command
  fun bars(invoke: Invoke) {
    val dark = invoke.parseArgs(BarsArg::class.java).dark
    activity.runOnUiThread {
      val w = activity.window
      WindowCompat.getInsetsController(w, w.decorView).apply {
        isAppearanceLightStatusBars = !dark
        isAppearanceLightNavigationBars = !dark
      }
      ads?.colours(dark)
      activity.findViewById<android.view.View>(android.R.id.content).setBackgroundColor(Color.parseColor(if (dark) "#141918" else "#f5f7f6"))
      invoke.resolve()
    }
  }

  @Command
  fun awake(invoke: Invoke) {
    val on = invoke.parseArgs(AwakeArg::class.java).on
    activity.runOnUiThread {
      if (on) activity.window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      else activity.window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      invoke.resolve()
    }
  }
}
