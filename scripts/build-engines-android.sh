#!/usr/bin/env bash
# Builds the engines for 64-bit Android phones, once per chip generation:
#   v80 any 64-bit phone, v82 about 2019 on (dotprod), v86 about 2022 on (i8mm).
# Rust picks the fastest one the phone supports. Pass "x86_64" to build for the emulator instead.
set -euo pipefail
cd "$(dirname "$0")/.."
NDK="${NDK_HOME:?Set NDK_HOME to your Android NDK folder}"
ENG="${ENGINES_DIR:-$PWD/engines}"; OUT="${BUILD_DIR:-$PWD/engines/build}"
# The folder is shared between chip generations: only the maths kernels differ, so only they are rebuilt.
build() { # engine abi suffix arch
  local e=$1 abi=$2 suf=$3 arch=$4 dir="$OUT/$1-$2" jni="src-tauri/gen/android/app/src/main/jniLibs/$2"
  cmake -S "native/$e" -B "$dir" -G Ninja -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_TOOLCHAIN_FILE="$NDK/build/cmake/android.toolchain.cmake" -DANDROID_ABI="$abi" -DANDROID_PLATFORM=android-28 -DANDROID_STL=c++_static \
    -DWREN_ARM_ARCH="$arch" -DLLAMA_DIR="$ENG/llama.cpp" -DSD_DIR="$ENG/stable-diffusion.cpp" > "$dir.log" 2>&1 || { tail -20 "$dir.log"; return 1; }
  ninja -C "$dir" "wren_$e" >> "$dir.log" 2>&1 || { grep -m5 -A5 'error:' "$dir.log"; return 1; }
  mkdir -p "$jni"; cp "$(find "$dir" -maxdepth 2 -name "libwren_$e.so")" "$jni/libwren_$e$suf.so"
}
mkdir -p "$OUT"
if [ "${1:-}" = x86_64 ]; then
  for e in ${ONLY:-chat image}; do build $e x86_64 "" ""; done
else
  for e in ${ONLY:-chat image}; do
    build $e arm64-v8a _v80 armv8-a
    build $e arm64-v8a _v82 armv8.2-a+dotprod+fp16
    # For pictures the v82 build is the fastest on every newer phone: ggml switches its
    # half-float matrix kernels off when i8mm is on, and those do most of the work there.
    [ "$e" = image ] || build $e arm64-v8a _v86 armv8.6-a+dotprod+fp16+i8mm
  done
fi
ls -la src-tauri/gen/android/app/src/main/jniLibs/*
