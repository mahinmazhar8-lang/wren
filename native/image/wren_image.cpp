#include "../wren_engine.h"
#include "stable-diffusion.h"

#include <atomic>
#include <cstdio>
#include <cstring>

namespace {

struct Image {
    sd_ctx_t * ctx = nullptr;
    wren_cb    cb  = nullptr;
    void *     ud  = nullptr;
    std::atomic<bool> stopped{false};
    ~Image() { if (ctx) sd_ctx_free(ctx); }
};

void set_err(char * err, int cap, const char * msg) {
    if (err && cap > 0) snprintf(err, cap, "%s", msg && *msg ? msg : "The picture could not be made.");
}

void on_progress(const sd_generation_progress_t * p, void * data) {
    auto * g = static_cast<Image *>(data);
    if (!g->cb || g->stopped) return;
    // Only drawing steps are worth showing; other stages just give a chance to stop.
    const bool steps = p->stage && !strcmp(p->stage, "sampling");
    if (g->cb(steps ? WREN_EV_PROGRESS : WREN_EV_POLL, nullptr, p->completed, p->total, g->ud)) {
        g->stopped = true;
        sd_cancel_generation(g->ctx, SD_CANCEL_ALL);
    }
}

} // namespace

WREN_EXPORT void * wren_image_load(const char * model, int n_threads, char * err, int cap) {
    sd_set_log_callback([](enum sd_log_level_t l, const char * t, void *) { if (l == SD_LOG_ERROR) fputs(t, stderr); }, nullptr, false);
    auto * g = new Image();
    sd_ctx_opt_t * o = sd_ctx_opt_create();
    bool ok = o && sd_opt_set_string(o, "model_path", model) == SD_STATUS_OK &&
              sd_opt_set_int(o, "n_threads", n_threads) == SD_STATUS_OK &&
              sd_opt_set_bool(o, "enable_mmap", true) == SD_STATUS_OK &&
              sd_ctx_create(o, &g->ctx) == SD_STATUS_OK;
    const sd_progress_options_t po = {};
    ok = ok && sd_ctx_set_progress_callback(g->ctx, on_progress, g, &po) == SD_STATUS_OK;
    if (!ok) set_err(err, cap, sd_get_last_error());
    sd_opt_free(o);
    if (!ok) { delete g; return nullptr; }
    return g;
}

WREN_EXPORT void wren_image_free(void * h) { delete static_cast<Image *>(h); }

// Writes width*height*3 RGB bytes to `out`.
WREN_EXPORT int wren_image_generate(void * h, const char * prompt, const char * negative, int width, int height, int steps, float cfg,
                                    const char * method, const char * scheduler, int64_t seed, wren_cb cb, void * ud, uint8_t * out,
                                    char * err, int cap) {
    auto & g = *static_cast<Image *>(h);
    g.cb = cb; g.ud = ud; g.stopped = false;
    sd_cancel_generation(g.ctx, SD_CANCEL_RESET);
    sd_img_gen_opt_t * o = sd_img_gen_opt_create();
    sd_result_t * r = nullptr;
    auto str = [&](const char * k, const char * v) { return !v || !*v || sd_opt_set_string(o, k, v) == SD_STATUS_OK; };
    bool ok = o && str("prompt", prompt) && str("negative_prompt", negative) && str("sample.method", method) &&
              str("sample.scheduler", scheduler) && sd_opt_set_int(o, "width", width) == SD_STATUS_OK &&
              sd_opt_set_int(o, "height", height) == SD_STATUS_OK && sd_opt_set_int(o, "seed", seed) == SD_STATUS_OK &&
              sd_opt_set_int(o, "sample.steps", steps) == SD_STATUS_OK &&
              sd_opt_set_float(o, "sample.guidance.txt_cfg", cfg) == SD_STATUS_OK &&
              sd_generate_image(g.ctx, o, &r) == SD_STATUS_OK;
    int rc = WREN_ERROR;
    if (g.stopped) {
        rc = WREN_STOPPED;
    } else if (!ok) {
        set_err(err, cap, sd_get_last_error());
    } else {
        const sd_tensor_t * t = sd_result_get_image(r, 0);
        const size_t want = (size_t) width * height * 3;
        if (t && sd_tensor_type(t) == SD_TENSOR_U8 && sd_tensor_byte_size(t) == want) {
            memcpy(out, sd_tensor_data(t), want);
            rc = WREN_DONE;
        } else {
            set_err(err, cap, "The picture came back in an unexpected format.");
        }
    }
    sd_result_free(r);
    sd_opt_free(o);
    g.cb = nullptr;
    return rc;
}
