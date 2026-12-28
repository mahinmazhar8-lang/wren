#!/usr/bin/env bash
# Downloads the exact engine versions Wren is built with into engines/.
set -euo pipefail
cd "$(dirname "$0")/.."
source native/engines.env
get() { # name repo commit
  if [ "$(git -C "engines/$1" rev-parse HEAD 2>/dev/null || true)" != "$3" ]; then
    rm -rf "engines/$1"; mkdir -p "engines/$1"
    git -C "engines/$1" init -q
    git -C "engines/$1" fetch -q --depth 1 "$2" "$3"
    git -C "engines/$1" checkout -q FETCH_HEAD
  fi
}
get llama.cpp "$LLAMA_REPO" "$LLAMA_COMMIT"
get stable-diffusion.cpp "$SD_REPO" "$SD_COMMIT"
git -C engines/stable-diffusion.cpp submodule update -q --init --depth 1 ggml

# The chat model that ships inside the app
F=LFM2.5-230M-Q4_0.gguf
if [ ! -f starter/starter.gguf ]; then
  mkdir -p starter
  curl -fL -o starter/starter.gguf.part "https://huggingface.co/LiquidAI/LFM2.5-230M-GGUF/resolve/main/$F"
  mv starter/starter.gguf.part starter/starter.gguf
fi
# WITH_STARTER=1 packs it into the Android app (191 MB). Without it the app is small and fetches the model itself.
A=src-tauri/gen/android/app/src/main/assets
mkdir -p "$A"
if [ -n "${WITH_STARTER:-}" ]; then cp starter/starter.gguf "$A/starter.gguf"; else rm -f "$A/starter.gguf"; fi
