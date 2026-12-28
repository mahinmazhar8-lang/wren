# Ads

Ads come from Google AdMob, on Android only.

A banner sits in a strip at the top of the chat from the first message on, and hides on every other screen. `src-tauri/gen/android/app/src/main/java/app/wren/mobile/Ads.kt` explains why it is there: AdMob warns against ads beside a chat text box, ads that move, and ads that push content around.

Ads need the internet. They start by themselves when the phone comes online, without restarting the app, and leave no gap when it is offline. Nothing is requested before the person accepts the terms.

After one finished reply in four, a small picture ad also appears under the reply. It is only shown while nothing on the page moves. Because children use Wren, ads are requested as child-directed with a G rating; Google Play's Families policy asks for this.

The IDs in `src-tauri/gen/android/admob.properties` are Google's public test IDs, which show "Test Ad" and earn nothing. To earn money:

1. In [AdMob](https://apps.admob.com), add the app (Android) and create two **Banner** ad units, one for the strip and one for the picture ad. Set its refresh to 60 seconds or more; AdMob allows 30 to 150.
2. Under Privacy & messaging, create the European consent message. Without it, no ads show in Europe and the UK.
3. Under Settings, Test devices, add your own phone. Tapping your own live ads can get the account closed.
4. Put the app ID (with `~`) and the two ad unit IDs (with `/`) in `admob.properties` and rebuild.
5. Publish the app in Google Play and link it in AdMob. Until then AdMob limits how many ads it serves.

`ui/ads/ads.json` can hold your own ads instead: they show inside the chat, in one line while Wren works and as a small card under the newest answer. The list is empty while AdMob is in use. Each entry has a `line`, `title`, `text`, `url` (https only) and `image`. To change them without a new app version, host the file publicly and build with `WREN_ADS_URL` set to its address.
