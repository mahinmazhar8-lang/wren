#include "../wren_engine.h"
#include "llama.h"
#include "mtmd.h"
#include "mtmd-helper.h"

#include <algorithm>
#include <cstdio>
#include <string>
#include <vector>

namespace {

struct Chat {
    llama_model *   model = nullptr;
    llama_context * ctx   = nullptr;
    int             n_batch = 512;
    std::string     cached;       // exact text currently held in the context
    int             n_past = 0;
    wren_cb         cb = nullptr; // only set while generating
    void *          ud = nullptr;
    bool            stopped = false;
    mtmd_context *  eyes = nullptr; // sees photos, loaded when first needed
    uint64_t             photo = 0; // the photo last looked at, and the memory of having seen it
    std::vector<uint8_t> seen;
    llama_pos            seen_pos = 0;

    ~Chat() {
        if (eyes) mtmd_free(eyes);
        if (ctx) llama_free(ctx);
        if (model) llama_model_free(model);
    }
};

void set_err(char * err, int cap, const char * msg) {
    if (err && cap > 0) snprintf(err, cap, "%s", msg);
}

bool on_abort(void * p) {
    auto * c = static_cast<Chat *>(p);
    if (c->cb && !c->stopped && c->cb(WREN_EV_POLL, nullptr, 0, 0, c->ud)) c->stopped = true;
    return c->stopped;
}

std::vector<llama_token> tokenize(const Chat & c, const char * s, size_t n, bool start) {
    const llama_vocab * v = llama_model_get_vocab(c.model);
    std::vector<llama_token> out(n + 8);
    int k = llama_tokenize(v, s, (int32_t) n, out.data(), (int32_t) out.size(), start, true);
    if (k < 0) {
        out.resize(-k);
        k = llama_tokenize(v, s, (int32_t) n, out.data(), (int32_t) out.size(), start, true);
    }
    out.resize(std::max(k, 0));
    return out;
}

void reset(Chat & c) {
    llama_memory_clear(llama_get_memory(c.ctx), true);
    c.cached.clear();
    c.n_past = 0;
}

} // namespace

WREN_EXPORT void * wren_chat_load(const char * path, int n_ctx, int n_threads, int gpu, char * err, int cap) {
    static const bool once = [] {
        llama_log_set([](ggml_log_level l, const char * t, void *) {
            if (l == GGML_LOG_LEVEL_ERROR) fputs(t, stderr);
        }, nullptr);
        llama_backend_init();
        return true;
    }();
    (void) once;

    auto * c = new Chat();
    auto mp = llama_model_default_params();
    mp.n_gpu_layers = gpu ? -1 : 0;
    c->model = llama_model_load_from_file(path, mp);
    if (!c->model) {
        set_err(err, cap, "The model file could not be read.");
        delete c;
        return nullptr;
    }
    auto cp = llama_context_default_params();
    cp.n_ctx           = n_ctx;
    cp.n_batch         = c->n_batch;
    cp.n_ubatch        = c->n_batch;
    cp.n_outputs_max   = 1;
    cp.n_threads       = n_threads;
    cp.n_threads_batch = n_threads;
    cp.no_perf         = true;
    cp.abort_callback      = on_abort;
    cp.abort_callback_data = c;
    c->ctx = llama_init_from_model(c->model, cp);
    if (!c->ctx) {
        set_err(err, cap, "There is not enough free memory for this model.");
        delete c;
        return nullptr;
    }
    return c;
}

WREN_EXPORT void wren_chat_free(void * h) { delete static_cast<Chat *>(h); }

WREN_EXPORT int wren_chat_count(void * h, const char * text, int len) {
    return (int) tokenize(*static_cast<Chat *>(h), text, len, true).size();
}

// Looks at one photo and answers `prompt`, which holds the marker "<__media__>" where the photo goes.
// Always the most likely words: this is for reading, not for being creative.
WREN_EXPORT int wren_chat_see(void * h, const char * eyes, const uint8_t * photo, int photo_len, const char * prompt, int prompt_len,
                              int max_tokens, int n_threads, wren_cb cb, void * ud, char * err, int cap) {
    auto & c = *static_cast<Chat *>(h);
    c.cb = cb; c.ud = ud; c.stopped = false;
    struct Clear { Chat & c; ~Clear() { c.cb = nullptr; } } clear{c};
    reset(c);
    auto fail = [&](const char * msg) {
        reset(c);
        if (c.stopped) return (int) WREN_STOPPED;
        set_err(err, cap, msg);
        return (int) WREN_ERROR;
    };
    if (!c.eyes) {
        mtmd_helper_log_set([](ggml_log_level l, const char * t, void *) { if (l == GGML_LOG_LEVEL_ERROR) fputs(t, stderr); }, nullptr);
        auto p = mtmd_context_params_default();
        p.use_gpu = false;
        p.print_timings = false;
        p.warmup = false;
        p.n_threads = n_threads;
        p.image_max_tokens = 1024; // about a million pixels: finer costs far more time and reads hardly better
        c.eyes = mtmd_init_from_file(eyes, c.model, p);
        if (!c.eyes) return fail("The part that reads photos could not start.");
    }
    auto bmp = mtmd_helper_bitmap_init_from_buf(c.eyes, photo, photo_len, false, mtmd_helper_init_opt_default());
    if (!bmp.bitmap) return fail("The photo could not be read.");
    mtmd_input_chunks * chunks = mtmd_input_chunks_init();
    struct Free { mtmd_bitmap * b; mtmd_input_chunks * k; ~Free() { mtmd_bitmap_free(b); mtmd_input_chunks_free(k); } } tidy{bmp.bitmap, chunks};
    const std::string text(prompt, prompt_len);
    mtmd_input_text in{text.c_str(), text.size(), true, true};
    const mtmd_bitmap * one = bmp.bitmap;
    if (mtmd_tokenize(c.eyes, chunks, &in, &one, 1) != 0) return fail("The photo could not be read.");
    const int n_ctx = (int) llama_n_ctx(c.ctx);
    if ((int) mtmd_helper_get_n_tokens(chunks) + max_tokens + 8 > n_ctx) max_tokens = n_ctx - 8 - (int) mtmd_helper_get_n_tokens(chunks);
    if (max_tokens < 32) return fail("This photo is too big for the model.");
    uint64_t key = 1469598103934665603ull;
    for (int i = 0; i < photo_len; i++) key = (key ^ photo[i]) * 1099511628211ull;
    llama_pos past = 0;
    const size_t n = mtmd_input_chunks_size(chunks);
    size_t at = 0;
    // a second question about the same photo starts from the memory of it
    if (c.photo == key && !c.seen.empty() && llama_state_seq_set_data(c.ctx, c.seen.data(), c.seen.size(), 0) == c.seen.size()) {
        while (at < n && mtmd_input_chunk_get_type(mtmd_input_chunks_get(chunks, at)) == MTMD_INPUT_CHUNK_TYPE_TEXT) at++;
        while (at < n && mtmd_input_chunk_get_type(mtmd_input_chunks_get(chunks, at)) != MTMD_INPUT_CHUNK_TYPE_TEXT) at++;
        past = c.seen_pos;
    } else {
        reset(c);
        c.seen.clear();
        c.photo = 0;
    }
    for (; at < n; at++) {
        const auto * k = mtmd_input_chunks_get(chunks, at);
        if (cb(WREN_EV_PROGRESS, nullptr, (int64_t) at, (int64_t) n, ud)) { c.stopped = true; return fail(""); }
        if (mtmd_helper_eval_chunk_single(c.eyes, c.ctx, k, past, 0, c.n_batch, at + 1 == n, &past) != 0) return fail("The photo could not be read.");
        const bool image = mtmd_input_chunk_get_type(k) != MTMD_INPUT_CHUNK_TYPE_TEXT;
        if (image && (at + 1 == n || mtmd_input_chunk_get_type(mtmd_input_chunks_get(chunks, at + 1)) == MTMD_INPUT_CHUNK_TYPE_TEXT)) {
            c.seen.resize(llama_state_seq_get_size(c.ctx, 0));
            if (llama_state_seq_get_data(c.ctx, c.seen.data(), c.seen.size(), 0) == c.seen.size()) { c.photo = key; c.seen_pos = past; }
            else c.seen.clear();
        }
    }

    const llama_vocab * vocab = llama_model_get_vocab(c.model);
    llama_sampler * s = llama_sampler_init_greedy();
    struct FreeS { llama_sampler * s; ~FreeS() { llama_sampler_free(s); } } free_s{s};
    char buf[256];
    int rc = WREN_LENGTH;
    for (int i = 0; i < max_tokens; i++) {
        llama_token t = llama_sampler_sample(s, c.ctx, -1);
        if (llama_vocab_is_eog(vocab, t)) { rc = WREN_DONE; break; }
        const int n = llama_token_to_piece(vocab, t, buf, sizeof buf, 0, false);
        if (llama_decode(c.ctx, llama_batch_get_one(&t, 1)) != 0) return fail("The model stopped unexpectedly.");
        if (n > 0 && cb(WREN_EV_TEXT, buf, n, 0, ud)) { rc = WREN_STOPPED; break; }
    }
    reset(c); // the photo is not part of the conversation that follows
    return rc;
}

// Continues from the cached context when `prompt` extends it, so a follow-up
// message only has to read the new part of the conversation.
WREN_EXPORT int wren_chat_generate(void * h, const char * prompt, int prompt_len, int max_tokens, float temp, float top_p,
                                   int top_k, float presence, uint32_t seed, wren_cb cb, void * ud, char * err, int cap) {
    auto & c = *static_cast<Chat *>(h);
    c.cb = cb; c.ud = ud; c.stopped = false;
    struct Clear { Chat & c; ~Clear() { c.cb = nullptr; } } clear{c};

    const std::string text(prompt, prompt_len);
    if (c.cached.empty() || text.size() <= c.cached.size() || text.compare(0, c.cached.size(), c.cached) != 0) reset(c);
    auto toks = tokenize(c, text.data() + c.cached.size(), text.size() - c.cached.size(), c.cached.empty());
    const int n_ctx = (int) llama_n_ctx(c.ctx);
    if (toks.empty() || c.n_past + (int) toks.size() + 8 > n_ctx) {
        reset(c);
        set_err(err, cap, "This conversation is too long for the model.");
        return WREN_ERROR;
    }

    auto fail = [&](const char * msg) {
        reset(c); // a failed or aborted decode leaves the state unusable
        if (c.stopped) return (int) WREN_STOPPED;
        set_err(err, cap, msg);
        return (int) WREN_ERROR;
    };

    const int total = (int) toks.size();
    for (int i = 0; i < total;) {
        const int n = std::min(c.n_batch, total - i);
        if (llama_decode(c.ctx, llama_batch_get_one(toks.data() + i, n)) != 0) return fail("The model could not read the message.");
        i += n;
        c.n_past += n;
        if (cb(WREN_EV_PROGRESS, nullptr, i, total, ud)) { c.stopped = true; return fail(""); }
    }
    c.cached = text;

    const llama_vocab * vocab = llama_model_get_vocab(c.model);
    llama_sampler * s = llama_sampler_chain_init(llama_sampler_chain_default_params());
    struct FreeS { llama_sampler * s; ~FreeS() { llama_sampler_free(s); } } free_s{s};
    if (temp <= 0.0f) {
        llama_sampler_chain_add(s, llama_sampler_init_greedy());
    } else {
        // top-k first: penalties over the whole vocabulary are slow on a phone
        llama_sampler_chain_add(s, llama_sampler_init_top_k(top_k));
        if (presence != 0.0f)
            llama_sampler_chain_add(s, llama_sampler_init_penalties(llama_vocab_n_tokens(vocab), 64, 1.0f, 0.0f, presence));
        llama_sampler_chain_add(s, llama_sampler_init_top_p(top_p, 1));
        llama_sampler_chain_add(s, llama_sampler_init_temp(temp));
        llama_sampler_chain_add(s, llama_sampler_init_dist(seed));
    }

    char buf[256];
    for (int i = 0; i < max_tokens; i++) {
        llama_token t = llama_sampler_sample(s, c.ctx, -1);
        if (llama_vocab_is_eog(vocab, t)) return WREN_DONE;
        const int n = llama_token_to_piece(vocab, t, buf, sizeof buf, 0, false);
        if (c.n_past + 1 >= n_ctx) return WREN_LENGTH;
        if (llama_decode(c.ctx, llama_batch_get_one(&t, 1)) != 0) return fail("The model stopped unexpectedly.");
        c.n_past++;
        if (n > 0) {
            c.cached.append(buf, n);
            if (cb(WREN_EV_TEXT, buf, n, 0, ud)) return WREN_STOPPED;
        }
    }
    return WREN_LENGTH;
}
