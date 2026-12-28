# Releasing

GitHub doesn't accept files over 100 MB in a repository, so the app is attached to a **release** instead.

## By hand

1. On the repository page, open **Releases**, then **Draft a new release**.
2. Choose a tag such as `v1.0.0`.
3. Drop `Wren.apk` into the box for files. Keep that exact name: the download link in the README depends on it.
4. Press **Publish release**.

## Automatically

On the repository page, open **Actions**, then **Release**, then **Run workflow**, and type the new version, such as `v1.2.1`. It builds, signs and publishes the app. Add these under **Settings, Secrets and variables, Actions** first:

| Secret | Value |
| --- | --- |
| `KEYSTORE_BASE64` | Your `wren-release.jks`, encoded with `base64 -w0 wren-release.jks` |
| `KEYSTORE_PROPERTIES` | The full text of `keystore.properties` |

Phones only accept an update signed with the same key as the installed app. Keep a backup of the key somewhere safe and private.

## The lesson voice

The app downloads `voice/wren-voice-1.bin` from this repository and checks its fingerprint against `core/assets/voice-list.bin`. Never change or move that file: installed apps depend on it. If the recordings change, add `voice/wren-voice-2.bin` and change the address in `core/src/recorded.rs`.
