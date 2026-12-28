#!/usr/bin/env bash
# Builds the iPhone app. Needs a Mac with Xcode, Rust, CMake and Ninja.
# Set APPLE_DEVELOPMENT_TEAM to your Apple team ID first.
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname)" = Darwin ] || { echo "The iPhone app can only be built on a Mac."; exit 1; }
rustup target add aarch64-apple-ios
scripts/fetch-engines.sh
for e in chat image; do
  cmake -S "native/$e" -B "engines/build/$e-ios" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_SYSTEM_NAME=iOS \
    -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET=16.0 -DGGML_METAL_EMBED_LIBRARY=ON \
    -DWREN_ARM_ARCH=armv8.4-a+dotprod+fp16 -DLLAMA_DIR="$PWD/engines/llama.cpp" -DSD_DIR="$PWD/engines/stable-diffusion.cpp"
  ninja -C "engines/build/$e-ios" "wren_$e"
  mkdir -p engines/ios
  rm -rf "engines/ios/wren_$e.framework"
  cp -R "$(find "engines/build/$e-ios" -name "wren_$e.framework" -type d | head -1)" engines/ios/
done
[ -d src-tauri/gen/apple ] || cargo tauri ios init --ci
cargo tauri ios build
