# Building Wren

## Build for Android

Needs Rust, CMake, Ninja, Java 17 or newer, the Android SDK and NDK 28, and `cargo install tauri-cli`.

```bash
scripts/fetch-engines.sh
```

```bash
scripts/build-engines-android.sh
```

```bash
scripts/build-android.sh
```

This makes `Wren.apk`. It is signed with `src-tauri/gen/android/wren-release.jks`. Keep that file and `keystore.properties` private and backed up: Android only accepts an update signed with the same key.

## Build for iPhone

On a Mac with Xcode, set `APPLE_DEVELOPMENT_TEAM` to your team ID, then:

```bash
scripts/build-ios.sh
```

The iPhone build has not been run yet, because it can't be made on the machine Wren was written on. Expect to fix a few things the first time.

## Updating models without a new app version

Wren checks each installed model's page on Hugging Face for a new version of the same file. To offer a whole new generation of models, host an edited copy of `core/catalog.json` somewhere public and build with `WREN_CATALOG_URL` set to its address. Raise `ENGINE` in `core/src/catalog.rs` when a model needs newer engines, so older apps skip it.

## Tests

```bash
cargo test -p wren-core
```

The lesson recordings are not kept in the source. To check them too, set `WREN_VOICE` to the downloaded `wren-voice.bin`.

## Run it on a computer

Build the engines for your computer into one folder, then:

```bash
WREN_LIB_DIR=/path/to/engines cargo run --profile fast -p wren-dev -- ./data ./ui
```

Open the address it prints.
