// C interface between the Rust core and the two C++ inference engines.
// Each engine is its own shared library, so their private ggml copies never meet.
#pragma once
#include <stdint.h>
#define WREN_EXPORT extern "C" __attribute__((visibility("default")))

enum { WREN_EV_TEXT = 0, WREN_EV_PROGRESS = 1, WREN_EV_POLL = 2 };
// TEXT: data/len is a UTF-8 fragment. PROGRESS: a of b done. POLL: nothing.
// Return non-zero to stop.
typedef int (*wren_cb)(int event, const char * data, int64_t a, int64_t b, void * ud);

enum { WREN_DONE = 0, WREN_LENGTH = 1, WREN_STOPPED = 2, WREN_ERROR = -1 };
