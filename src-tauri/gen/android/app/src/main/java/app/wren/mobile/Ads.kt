package app.wren.mobile

import android.app.Activity
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import android.widget.FrameLayout
import com.google.android.gms.ads.AdListener
import com.google.android.gms.ads.AdRequest
import com.google.android.gms.ads.AdSize
import com.google.android.gms.ads.AdView
import com.google.android.gms.ads.AgeRestrictedTreatment
import com.google.android.gms.ads.LoadAdError
import com.google.android.gms.ads.MobileAds
import com.google.android.gms.ads.RequestConfiguration
import com.google.android.ump.ConsentInformation
import com.google.android.ump.ConsentRequestParameters
import com.google.android.ump.UserMessagingPlatform
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

/**
 * One Google AdMob banner in a fixed strip above the chat.
 *
 * It sits at the top because AdMob's rules warn against ads next to a chat text box, ads that move with
 * the content, and ads that push content around under a finger. So the strip takes its space before the ad
 * arrives, keeps a gap to the buttons below, and never overlaps the page. How often the ad changes is set in
 * AdMob (30 to 150 seconds; 60 or more is recommended), not here.
 */
class Ads(private val activity: Activity, private val page: WebView) {
  private val gap = dp(10)
  private var strip: FrameLayout? = null
  private var ad: AdView? = null
  private var wanted = false
  private var dark = false
  private val started = AtomicBoolean(false)
  private val consent: ConsentInformation = UserMessagingPlatform.getConsentInformation(activity)

  private fun dp(n: Int) = (n * activity.resources.displayMetrics.density).toInt()

  /** Asks for consent where the law requires it, then gets ready. `done` says whether to offer "Ad privacy choices". */
  fun start(done: (Boolean) -> Unit) {
    var told = false
    val finish = {
      if (consent.canRequestAds()) prepare()
      if (!told) {
        told = true
        done(consent.privacyOptionsRequirementStatus == ConsentInformation.PrivacyOptionsRequirementStatus.REQUIRED)
      }
    }
    consent.requestConsentInfoUpdate(
      activity,
      ConsentRequestParameters.Builder().setTagForUnderAgeOfConsent(true).build(),
      { UserMessagingPlatform.loadAndShowConsentFormIfRequired(activity) { finish() } },
      { finish() }, // offline, for example: a choice made earlier still counts
    )
    // no need to wait when the person already chose in an earlier session
    if (consent.canRequestAds()) prepare()
  }

  fun privacy(done: (String?) -> Unit) = UserMessagingPlatform.showPrivacyOptionsForm(activity) { e -> done(e?.message) }

  private fun prepare() {
    if (started.getAndSet(true)) return
    thread {
      MobileAds.setRequestConfiguration(
        // Children use this app: only general-audience ads, not based on who is watching.
        RequestConfiguration.Builder()
          .setMaxAdContentRating(RequestConfiguration.MAX_AD_CONTENT_RATING_G)
          .setAgeRestrictedTreatment(AgeRestrictedTreatment.CHILD)
          .build()
      )
      MobileAds.initialize(activity) { activity.runOnUiThread { if (wanted) show(true) } }
    }
  }

  /** Shows or hides the strip. Only the chat screen shows it. */
  fun show(on: Boolean) {
    wanted = on
    if (!on) {
      ad?.pause()
      strip?.visibility = View.GONE
      return room(0)
    }
    if (!started.get()) return
    if (ad == null) load() else {
      ad?.resume()
      strip?.visibility = View.VISIBLE
      room(strip?.layoutParams?.height ?: 0)
    }
  }

  private fun load() {
    val content = page.parent as? ViewGroup ?: return
    val metrics = activity.resources.displayMetrics
    val width = ((if (content.width > 0) content.width - content.paddingLeft - content.paddingRight else metrics.widthPixels) / metrics.density).toInt()
    val size = AdSize.getCurrentOrientationAnchoredAdaptiveBannerAdSize(activity, width)
    val height = size.getHeightInPixels(activity) + gap
    val view = AdView(activity).apply {
      adUnitId = BuildConfig.ADMOB_BANNER
      setAdSize(size)
      adListener = object : AdListener() {
        var shown = false

        override fun onAdLoaded() { shown = true }

        override fun onAdFailedToLoad(e: LoadAdError) {
          // Nothing to show (offline, or no ad available): give the space back and try again with the next
          // message. If only a later change of ad failed, the one on screen stays.
          if (!shown) clear()
        }
      }
    }
    val box = FrameLayout(activity).apply {
      addView(view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.CENTER_HORIZONTAL))
      // a line between the ad and the app, so nobody takes one for the other
      addView(View(activity), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1), Gravity.BOTTOM))
    }
    content.addView(box, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, height, Gravity.TOP))
    ad = view
    strip = box
    colours(dark)
    room(height)
    view.loadAd(AdRequest.Builder().build())
  }

  /** Moves the page down so the two never overlap. */
  private fun room(height: Int) {
    val p = page.layoutParams as? ViewGroup.MarginLayoutParams ?: return
    if (p.topMargin == height) return
    p.topMargin = height
    page.layoutParams = p
  }

  fun colours(isDark: Boolean) {
    dark = isDark
    strip?.setBackgroundColor(Color.parseColor(if (isDark) "#0f1312" else "#e8edeb"))
    strip?.getChildAt(1)?.setBackgroundColor(Color.parseColor(if (isDark) "#323c39" else "#d8dfdc"))
  }

  // ---------- the picture card after some replies ----------
  // The page leaves an empty space at the end of a reply and says where it is. The ad is only put there while
  // the page stands still and the whole space is visible, so it can never slide under a finger or cover a button.
  private var card: AdView? = null

  /** Fetches a small picture ad; answers with its height, or 0 when there is none to show. */
  fun loadCard(widthDp: Int, done: (Int) -> Unit) {
    if (!started.get() || !consent.canRequestAds()) return done(0)
    val content = page.parent as? ViewGroup ?: return done(0)
    dropCard()
    var told = false
    val view = AdView(activity)
    view.adUnitId = BuildConfig.ADMOB_CARD
    view.setAdSize(AdSize.getInlineAdaptiveBannerAdSize(widthDp.coerceIn(200, 600), 160))
    view.visibility = View.INVISIBLE
    view.adListener = object : AdListener() {
      override fun onAdLoaded() {
        if (told) return
        told = true
        done(view.adSize?.height ?: 0)
      }

      override fun onAdFailedToLoad(e: LoadAdError) {
        if (told) return
        told = true
        dropCard()
        done(0)
      }
    }
    content.addView(view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.START))
    card = view
    view.loadAd(AdRequest.Builder().build())
  }

  /** x and y are where the space starts on the page. */
  fun placeCard(on: Boolean, x: Float, y: Float) {
    val c = card ?: return
    if (!on) { c.visibility = View.INVISIBLE; return }
    val d = activity.resources.displayMetrics.density
    c.translationX = (page.left - (page.parent as View).paddingLeft) + x * d
    c.translationY = (page.top - (page.parent as View).paddingTop) + y * d
    c.visibility = View.VISIBLE
  }

  fun dropCard() {
    card?.let { (it.parent as? ViewGroup)?.removeView(it); it.destroy() }
    card = null
  }

  fun pause() { ad?.pause(); card?.pause() }

  fun resume() { if (wanted) ad?.resume(); card?.resume() }

  /** After turning the phone the banner needs a new width. */
  fun turned() {
    if (ad == null) return
    clear()
    if (wanted) page.post { show(true) }
  }

  fun clear() {
    room(0)
    ad?.destroy()
    (strip?.parent as? ViewGroup)?.removeView(strip)
    ad = null
    strip = null
  }
}
