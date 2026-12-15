/* C header for the Rust functions in src/export.rs. */
#ifndef FFI_LAB_H
#define FFI_LAB_H
#include <stdint.h>

int32_t rd_add(int32_t a, int32_t b);
int64_t rd_word_count(const char *s);   /* -1: NULL or bad UTF-8 */
char *rd_version(void);                 /* free with rd_string_free */
void rd_string_free(char *p);

#endif
