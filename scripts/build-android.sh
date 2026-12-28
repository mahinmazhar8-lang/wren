#!/usr/bin/env bash
# Builds the installable Android app: Wren.apk in the project folder.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME to your Android SDK folder}" "${NDK_HOME:?Set NDK_HOME to your Android NDK folder}"
T="${1:-aarch64}"
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384"
cargo tauri android build --apk --target "$T" --ci
cp "$(ls -t src-tauri/gen/android/app/build/outputs/apk/*/release/*.apk | head -1)" Wren.apk
ls -la Wren.apk
