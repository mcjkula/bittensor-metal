#include <stddef.h>
#include <stdint.h>

void *memset(void *dst, int value, size_t len) {
    unsigned char *out = dst;
    for (size_t i = 0; i < len; ++i) out[i] = (unsigned char)value;
    return dst;
}

void *memcpy(void *dst, const void *src, size_t len) {
    unsigned char *out = dst;
    const unsigned char *in = src;
    for (size_t i = 0; i < len; ++i) out[i] = in[i];
    return dst;
}

void *memmove(void *dst, const void *src, size_t len) {
    unsigned char *out = dst;
    const unsigned char *in = src;
    if ((uintptr_t)out <= (uintptr_t)in) {
        for (size_t i = 0; i < len; ++i) out[i] = in[i];
    } else {
        for (size_t i = len; i > 0; --i) out[i - 1] = in[i - 1];
    }
    return dst;
}

void __aeabi_memcpy(void *d, const void *s, size_t n) { (void)memcpy(d, s, n); }
void __aeabi_memcpy4(void *d, const void *s, size_t n) { (void)memcpy(d, s, n); }
void __aeabi_memcpy8(void *d, const void *s, size_t n) { (void)memcpy(d, s, n); }
void __aeabi_memmove(void *d, const void *s, size_t n) { (void)memmove(d, s, n); }
void __aeabi_memmove4(void *d, const void *s, size_t n) { (void)memmove(d, s, n); }
void __aeabi_memmove8(void *d, const void *s, size_t n) { (void)memmove(d, s, n); }
void __aeabi_memset(void *d, size_t n, int c) { (void)memset(d, c, n); }
void __aeabi_memset4(void *d, size_t n, int c) { (void)memset(d, c, n); }
void __aeabi_memset8(void *d, size_t n, int c) { (void)memset(d, c, n); }
void __aeabi_memclr(void *d, size_t n) { (void)memset(d, 0, n); }
void __aeabi_memclr4(void *d, size_t n) { (void)memset(d, 0, n); }
void __aeabi_memclr8(void *d, size_t n) { (void)memset(d, 0, n); }
