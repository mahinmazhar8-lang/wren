// Doubles a picture's size and cleans up fine detail with Real-ESRGAN's compact
// network (realesr-general-x4v3, BSD-3-Clause): 3x3 convolutions and PReLUs, then a 4x
// pixel shuffle on top of the enlarged input. The 4x result is averaged down to 2x, which hides
// small mistakes and gives clean edges.
//
// The convolution is written out here because the general-purpose one is several times slower.
#include "../wren_engine.h"

#include <algorithm>
#include <atomic>
#include <cstring>
#include <thread>
#include <vector>

namespace {
constexpr int FEAT = 64, LAYERS = 34; // first, 32 in the body, last
constexpr int PAD = 16, TILE = 256;
constexpr int B = 16;                 // outputs computed together
constexpr int64_t WEIGHTS = 1213296;
typedef float vec __attribute__((vector_size(B * sizeof(float)), aligned(4)));

float half(uint16_t h) {
    const uint32_t s = (uint32_t) (h & 0x8000) << 16, e = (h >> 10) & 31, m = h & 1023;
    float f;
    if (e == 0) { f = m * (1.0f / 16777216.0f); return s ? -f : f; }
    const uint32_t u = s | ((e + 112) << 23) | (m << 13);
    memcpy(&f, &u, 4);
    return f;
}

struct Layer {
    int in, out;
    std::vector<float> w; // [out/B][9 taps][in][B]
    std::vector<float> bias, slope;
};

std::vector<Layer> load(const uint16_t * d) {
    std::vector<Layer> net(LAYERS);
    for (int i = 0; i < LAYERS; i++) {
        Layer & l = net[i];
        l.in = i ? FEAT : 3;
        l.out = i == LAYERS - 1 ? 48 : FEAT;
        l.w.resize((size_t) l.out * l.in * 9);
        for (int o = 0; o < l.out; o++) for (int c = 0; c < l.in; c++) for (int k = 0; k < 9; k++)
            l.w[((size_t) (o / B) * 9 + k) * l.in * B + (size_t) c * B + o % B] = half(*d++);
        for (int o = 0; o < l.out; o++) l.bias.push_back(half(*d++));
        if (i < LAYERS - 1) for (int o = 0; o < l.out; o++) l.slope.push_back(half(*d++));
    }
    return net;
}

// N neighbouring pixels, B outputs each. src points at the top-left tap of the first pixel.
template <int N> inline void kernel(const float * src, int stride, int in, const float * w, vec * result) {
    vec acc[N]; // local, so the compiler keeps it in registers
    for (int n = 0; n < N; n++) acc[n] = result[n];
    for (int k = 0; k < 9; k++) {
        const float * s = src + (k / 3) * stride + (k % 3) * in;
        for (int c = 0; c < in; c++, w += B) {
            const vec wv = *(const vec *) w;
#pragma GCC unroll 4
            for (int n = 0; n < N; n++) acc[n] += wv * s[n * in + c];
        }
    }
    for (int n = 0; n < N; n++) result[n] = acc[n];
}

// Rows y0..y1. src has a one-pixel border; both images are stored pixel by pixel.
void conv(const Layer & l, const float * src, float * dst, int W, int y0, int y1) {
    const int stride = (W + 2) * l.in;
    for (int y = y0; y < y1; y++) for (int b = 0; b < l.out / B; b++) {
        const float * w = l.w.data() + (size_t) b * 9 * l.in * B;
        const vec bias = *(const vec *) (l.bias.data() + b * B);
        const vec slope = l.slope.empty() ? vec{} : *(const vec *) (l.slope.data() + b * B);
        auto run = [&](int x, auto n) {
            constexpr int N = decltype(n)::value;
            vec acc[N];
            for (auto & a : acc) a = bias;
            kernel<N>(src + (size_t) y * stride + x * l.in, stride, l.in, w, acc);
            for (int i = 0; i < N; i++) {
                if (!l.slope.empty()) acc[i] = acc[i] > 0 ? acc[i] : acc[i] * slope;
                memcpy(dst + ((size_t) (y + 1) * (W + 2) + x + i + 1) * l.out + b * B, &acc[i], sizeof(vec));
            }
        };
        int x = 0;
        for (; x + 4 <= W; x += 4) run(x, std::integral_constant<int, 4>());
        for (; x < W; x++) run(x, std::integral_constant<int, 1>());
    }
}

// The network was trained with zeros outside the picture.
void clear_border(float * d, int W, int H, int ch) {
    const size_t row = (size_t) (W + 2) * ch;
    memset(d, 0, row * 4);
    memset(d + row * (H + 1), 0, row * 4);
    for (int y = 1; y <= H; y++) {
        memset(d + row * y, 0, ch * 4);
        memset(d + row * y + row - ch, 0, ch * 4);
    }
}
} // namespace

// rgb: w*h*3 bytes in. out: (2w)*(2h)*3 bytes. weights: the bundled half-float file.
WREN_EXPORT int wren_image_sharpen(const uint16_t * weights, int64_t count, const uint8_t * rgb, int w, int h, int threads,
                                   uint8_t * out, wren_cb cb, void * ud) {
    if (count != WEIGHTS || w < 1 || h < 1) return WREN_ERROR;
    const auto net = load(weights);
    std::vector<float> a, b;
    for (int ty = 0; ty < h; ty += TILE) for (int tx = 0; tx < w; tx += TILE) {
        const int tw = std::min(TILE, w - tx), th = std::min(TILE, h - ty), W = tw + 2 * PAD, H = th + 2 * PAD;
        a.assign((size_t) (W + 2) * (H + 2) * FEAT, 0);
        b.assign(a.size(), 0);
        for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) for (int c = 0; c < 3; c++) {
            const int sx = std::clamp(tx + x - PAD, 0, w - 1), sy = std::clamp(ty + y - PAD, 0, h - 1);
            a[((size_t) (y + 1) * (W + 2) + x + 1) * 3 + c] = rgb[((size_t) sy * w + sx) * 3 + c] / 255.0f;
        }
        for (const Layer & l : net) {
            if (cb && cb(WREN_EV_POLL, nullptr, 0, 0, ud)) return WREN_STOPPED;
            std::atomic<int> next{0};
            auto work = [&] { for (int y; (y = next.fetch_add(8)) < H;) conv(l, a.data(), b.data(), W, y, std::min(H, y + 8)); };
            std::vector<std::thread> pool;
            for (int t = 1; t < threads; t++) pool.emplace_back(work);
            work();
            for (auto & t : pool) t.join();
            clear_border(b.data(), W, H, l.out);
            a.swap(b);
        }
        for (int y = 0; y < th; y++) for (int x = 0; x < tw; x++) {
            const float * r = &a[((size_t) (y + PAD + 1) * (W + 2) + x + PAD + 1) * 48];
            for (int c = 0; c < 3; c++) for (int j = 0; j < 2; j++) for (int i = 0; i < 2; i++) {
                const float * p = r + c * 16 + j * 8 + i * 2;
                const float v = rgb[((size_t) (ty + y) * w + tx + x) * 3 + c] + (p[0] + p[1] + p[4] + p[5]) * 0.25f * 255.0f + 0.5f;
                out[((size_t) ((ty + y) * 2 + j) * (w * 2) + (tx + x) * 2 + i) * 3 + c] = (uint8_t) std::clamp(v, 0.0f, 255.0f);
            }
        }
    }
    return WREN_DONE;
}
