# Releasing

The app is `download/Wren.apk`, and the download link in the README points straight at it.

1. Raise the version in `Cargo.toml` and `src-tauri/tauri.conf.json`, and describe the changes in `CHANGELOG.md`.
2. Run `scripts/build-android.sh`, then copy `Wren.apk` over `download/Wren.apk`. Keep that exact name.
3. Commit and push. The link gives people the new version at once.

GitHub refuses files over 100 MB, so this is the small build, without the chat model inside. To make one with everything packed in (191 MB), run `WITH_STARTER=1 scripts/fetch-engines.sh` first and attach the result to a GitHub release.

Phones only accept an update signed with the same key as the installed app. Keep a backup of `wren-release.jks` and `keystore.properties` somewhere safe and private. They must never be in this repository.

## Building on GitHub

**Actions**, **Release**, **Run workflow** builds, signs and publishes a release. Add these under **Settings, Secrets and variables, Actions** first:

| Secret | Value |
| --- | --- |
| `KEYSTORE_BASE64` | Your `wren-release.jks`, encoded with `base64 -w0 wren-release.jks` |
| `KEYSTORE_PROPERTIES` | The full text of `keystore.properties` |

## The lesson voice

The app downloads `voice/wren-voice-1.bin` from this repository and checks its fingerprint against `core/assets/voice-list.bin`. Never change or move that file: installed apps depend on it. If the recordings change, add `voice/wren-voice-2.bin` and change the address in `core/src/recorded.rs`.
