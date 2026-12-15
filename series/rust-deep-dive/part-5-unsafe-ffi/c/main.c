/* A C program calling into Rust. Built by run_c.sh. */
#include <stdio.h>
#include "ffi_lab.h"

int main(void) {
    printf("rd_add(40, 2)      = %d\n", rd_add(40, 2));
    printf("rd_word_count(...) = %lld\n",
           (long long)rd_word_count("calling rust from c"));
    printf("rd_word_count(NULL)= %lld\n", (long long)rd_word_count(NULL));
    char *v = rd_version();
    printf("rd_version()       = %s\n", v);
    rd_string_free(v); /* Rust's allocator, Rust's free */
    return 0;
}
