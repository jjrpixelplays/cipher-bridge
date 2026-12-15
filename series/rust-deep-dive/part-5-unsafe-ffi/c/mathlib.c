/* A small C library that Rust calls into. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* FNV-1a 32-bit hash of a byte buffer. */
uint32_t cb_checksum(const uint8_t *data, size_t len) {
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < len; i++) {
        h ^= data[i];
        h *= 16777619u;
    }
    return h;
}

/* Call `cb` for each element, passing the caller's context pointer. */
void cb_for_each(const int32_t *xs, size_t n,
                 void (*cb)(int32_t, void *), void *ctx) {
    for (size_t i = 0; i < n; i++) cb(xs[i], ctx);
}

/* Returns a malloc'd string: the caller must free it with cb_free. */
char *cb_greet(const char *name) {
    size_t n = strlen(name) + 8;
    char *out = malloc(n);
    if (out) snprintf(out, n, "hello, %s", name);
    return out;
}

void cb_free(char *p) { free(p); }
