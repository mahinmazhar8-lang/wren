package app.wren.mobile

import android.graphics.BitmapFactory
import android.util.Base64
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.Text
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions

/** Reads the words in a photo. The reader is inside the app, so photos never leave the phone. */
object Reader {
  fun read(base64: String, done: (String?, String?) -> Unit) {
    val bytes = Base64.decode(base64, Base64.DEFAULT)
    val picture = BitmapFactory.decodeByteArray(bytes, 0, bytes.size) ?: return done(null, "The photo could not be read.")
    val reader = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS)
    reader.process(InputImage.fromBitmap(picture, 0))
      .addOnSuccessListener { done(tidy(it), null) }
      .addOnFailureListener { done(null, "The photo could not be read.") }
      .addOnCompleteListener { reader.close() }
  }

  /** Top to bottom, left to right, with small raised numbers written as powers: x² comes out as x^2. */
  private fun tidy(t: Text): String {
    val lines = t.textBlocks.flatMap { it.lines }.sortedWith(compareBy({ (it.boundingBox?.top ?: 0) }, { it.boundingBox?.left ?: 0 }))
    return lines.joinToString("\n") { line ->
      val b = StringBuilder()
      line.elements.forEachIndexed { i, e ->
        if (i > 0) b.append(' ')
        val signs = e.symbols
        val tall = signs.mapNotNull { it.boundingBox?.height() }.maxOrNull() ?: 0
        val foot = signs.mapNotNull { it.boundingBox?.bottom }.maxOrNull() ?: 0
        signs.forEachIndexed { k, s ->
          val r = s.boundingBox
          val before = signs.getOrNull(k - 1)?.text?.firstOrNull()
          val raised = r != null && tall > 0 && s.text.all { it.isDigit() } && before != null && (before.isLetter() || before == ')') && r.height() < tall * 0.75 && foot - r.bottom > tall * 0.3
          if (raised) b.append('^')
          b.append(s.text)
        }
      }
      b.toString()
    }.trim()
  }
}
