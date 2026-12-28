// Replaces stable-diffusion.cpp's vocab.cpp, which embeds about 40 MB of word lists
// for model families Wren doesn't offer. Stable Diffusion 1.x and 2.x only need CLIP's.
// To add a model of another family, include its table here as vocab.cpp does.
#include <stdexcept>
#include "tokenizers/vocab/vocab.h"
#include "tokenizers/vocab/clip_merges.hpp"

std::string load_clip_merges() {
    return std::string(reinterpret_cast<const char *>(clip_merges_utf8_c_str), sizeof(clip_merges_utf8_c_str));
}

static std::string missing() { throw std::runtime_error("This picture model isn't supported by this version of Wren."); }
std::string load_qwen2_merges() { return missing(); }
std::string load_mistral_merges() { return missing(); }
std::string load_mistral_vocab_json() { return missing(); }
std::string load_t5_tokenizer_json() { return missing(); }
std::string load_umt5_tokenizer_json() { return missing(); }
std::string load_gemma_merges() { return missing(); }
std::string load_gemma_vocab_json() { return missing(); }
