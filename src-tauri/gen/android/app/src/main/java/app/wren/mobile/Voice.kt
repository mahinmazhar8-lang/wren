package app.wren.mobile

import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import java.io.File
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Speaks and listens with the voices already on the phone, so nothing is added to the app's size. */
class Voice(private val context: Context) {
  private val main = Handler(Looper.getMainLooper())
  private var tts: TextToSpeech? = null
  private val ready = CountDownLatch(1)
  @Volatile private var ok = false
  private val waiting = ConcurrentHashMap<String, (Boolean) -> Unit>()
  private var count = 0

  /** Starts the voice once; the first call takes a moment. Must not run on the main thread. */
  private fun start(): Boolean {
    synchronized(this) {
      if (tts == null) {
        main.post {
          tts = TextToSpeech(context) { status ->
            ok = status == TextToSpeech.SUCCESS
            if (ok) setUp()
            ready.countDown()
          }
        }
      }
    }
    ready.await(12, TimeUnit.SECONDS)
    return ok
  }

  private var hindi = false

  private fun setUp() {
    val t = tts ?: return
    t.setOnUtteranceProgressListener(object : UtteranceProgressListener() {
      override fun onStart(id: String) {}
      override fun onDone(id: String) { waiting.remove(id)?.invoke(true) }
      @Deprecated("Deprecated in Java") override fun onError(id: String) { waiting.remove(id)?.invoke(false) }
      override fun onError(id: String, code: Int) { waiting.remove(id)?.invoke(false) }
      override fun onStop(id: String, interrupted: Boolean) { waiting.remove(id)?.invoke(false) }
    })
    choose(t)
  }

  /** Hinglish arrives in Hindi script, which the phone's Hindi voice reads well. */
  private fun fit(t: TextToSpeech, text: String) {
    val hi = text.any { it in '\u0900'..'\u097f' }
    if (hi != hindi) {
      hindi = hi
      choose(t)
    }
  }

  private fun choose(t: TextToSpeech) {
    val has = { l: Locale -> t.isLanguageAvailable(l) >= TextToSpeech.LANG_AVAILABLE }
    val own = Locale.getDefault()
    val india = Locale("hi", "IN")
    t.language = if (hindi && has(india)) india else if (own.language == "en" && has(own)) own else if (has(Locale.US)) Locale.US else own
    try {
      // the best voice that works without internet
      t.voices?.filter { it.locale.language == t.voice?.locale?.language && !it.isNetworkConnectionRequired && "notInstalled" !in it.features }
        ?.maxByOrNull { it.quality * 10 + if (it.locale == t.voice?.locale) 1 else 0 }?.let { t.voice = it }
    } catch (_: Exception) { /* some engines don't list their voices */ }
  }

  private fun id() = synchronized(this) { "w${++count}" }

  /** Records one line into a WAV file. */
  fun record(text: String, pitch: Float, rate: Float, out: File): Boolean {
    if (!start()) return false
    val t = tts ?: return false
    val done = CountDownLatch(1)
    var good = false
    val id = id()
    waiting[id] = { good = it; done.countDown() }
    synchronized(this) {
      fit(t, text)
      t.setPitch(pitch)
      t.setSpeechRate(rate)
      if (t.synthesizeToFile(text.take(TextToSpeech.getMaxSpeechInputLength() - 1), Bundle(), out, id) != TextToSpeech.SUCCESS) {
        waiting.remove(id)
        return false
      }
    }
    if (!done.await(40, TimeUnit.SECONDS)) waiting.remove(id)
    return good && out.length() > 44
  }

  /** Reads text aloud, a line at a time, and answers when it is finished or stopped. */
  fun say(text: String, style: String, done: (Boolean) -> Unit) {
    if (!start()) return done(false)
    val t = tts ?: return done(false)
    val (pitch, rate) = when (style) { "caveman" -> 0.6f to 0.88f; "kid" -> 1.22f to 0.94f; else -> 1f to 1f }
    val lines = text.split('\n').filter { it.isNotBlank() }.flatMap { it.chunked(3500) }
    if (lines.isEmpty()) return done(true)
    t.stop()
    fit(t, text)
    t.setPitch(pitch)
    t.setSpeechRate(rate)
    lines.forEachIndexed { i, l ->
      val id = id()
      if (i == lines.size - 1) waiting[id] = { done(true) }
      t.speak(l, if (i == 0) TextToSpeech.QUEUE_FLUSH else TextToSpeech.QUEUE_ADD, null, id)
    }
  }

  fun hush() {
    tts?.stop()
    // stopping ends every line that was waiting
    waiting.keys.toList().forEach { waiting.remove(it)?.invoke(false) }
  }

  // ---------- listening ----------
  private var ear: SpeechRecognizer? = null

  /** Listens for one sentence. Everything here runs on the main thread. */
  fun listen(language: String, part: (String) -> Unit, done: (String?, String?) -> Unit) = main.post {
    ear?.destroy()
    // Android 12 and later can understand speech without internet
    val local = Build.VERSION.SDK_INT >= 31 && SpeechRecognizer.isOnDeviceRecognitionAvailable(context)
    if (!local && !SpeechRecognizer.isRecognitionAvailable(context)) {
      done(null, "This phone has no speech recognition. Install “Speech Services by Google” from the Play Store.")
      return@post
    }
    hear(language.ifEmpty { Locale.getDefault().toLanguageTag() }, local, part, done)
  }

  private fun hear(language: String, local: Boolean, part: (String) -> Unit, done: (String?, String?) -> Unit) {
    val e = if (local && Build.VERSION.SDK_INT >= 31) SpeechRecognizer.createOnDeviceSpeechRecognizer(context) else SpeechRecognizer.createSpeechRecognizer(context)
    ear = e
    var over = false
    fun finish(text: String?, problem: String?) {
      if (over) return
      over = true
      if (ear === e) ear = null
      e.destroy()
      done(text, problem)
    }
    val best = { b: Bundle? -> b?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty() }
    e.setRecognitionListener(object : RecognitionListener {
      override fun onPartialResults(b: Bundle?) { best(b).takeIf { it.isNotBlank() }?.let(part) }
      override fun onResults(b: Bundle?) = finish(best(b), null)
      override fun onError(code: Int) {
        // the on-device language pack may be missing; the normal recogniser may still work
        if (local && !over && Build.VERSION.SDK_INT >= 31 && (code == SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED || code == SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE)) {
          over = true
          e.destroy()
          return hear(language, false, part, done)
        }
        when (code) {
          SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> finish("", null)
          SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> finish(null, "To talk without internet, download your language in the phone’s voice typing settings.")
          SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> finish(null, "Wren needs the microphone permission to listen.")
          else -> finish(null, "I couldn’t hear that. Please try again.")
        }
      }
      override fun onReadyForSpeech(b: Bundle?) {}
      override fun onBeginningOfSpeech() {}
      override fun onRmsChanged(v: Float) {}
      override fun onBufferReceived(b: ByteArray?) {}
      override fun onEndOfSpeech() {}
      override fun onEvent(t: Int, b: Bundle?) {}
    })
    e.startListening(
      Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
        .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
        .putExtra(RecognizerIntent.EXTRA_LANGUAGE, language)
        .putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
        .putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
        .putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, context.packageName)
    )
  }

  fun stopListening() = main.post { ear?.stopListening() }

  fun close() {
    ear?.destroy()
    ear = null
    tts?.shutdown()
    tts = null
  }
}
