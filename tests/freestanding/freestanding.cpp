#include <cstddef>
#include <functional>

extern "C" void* memset(void* dst, int value, std::size_t len) {
    auto* out = static_cast<unsigned char*>(dst);
    for (std::size_t i = 0; i < len; ++i) out[i] = static_cast<unsigned char>(value);
    return dst;
}

extern "C" void* memcpy(void* dst, const void* src, std::size_t len) {
    auto* out = static_cast<unsigned char*>(dst);
    const auto* in = static_cast<const unsigned char*>(src);
    for (std::size_t i = 0; i < len; ++i) out[i] = in[i];
    return dst;
}

extern "C" void* memmove(void* dst, const void* src, std::size_t len) {
    auto* out = static_cast<unsigned char*>(dst);
    const auto* in = static_cast<const unsigned char*>(src);
    if (!std::less<const unsigned char*>{}(in, out)) {
        for (std::size_t i = 0; i < len; ++i) out[i] = in[i];
    } else {
        for (std::size_t i = len; i > 0; --i) out[i - 1] = in[i - 1];
    }
    return dst;
}

extern "C" int memcmp(const void* a, const void* b, std::size_t len) {
    const auto* lhs = static_cast<const unsigned char*>(a);
    const auto* rhs = static_cast<const unsigned char*>(b);
    for (std::size_t i = 0; i < len; ++i) {
        if (lhs[i] != rhs[i]) return lhs[i] < rhs[i] ? -1 : 1;
    }
    return 0;
}

extern "C" std::size_t strlen(const char* s) {
    std::size_t len = 0;
    while (s[len] != '\0') ++len;
    return len;
}

extern "C" void __aeabi_memcpy(void* dst, const void* src, std::size_t len) { (void)memcpy(dst, src, len); }
extern "C" void __aeabi_memcpy4(void* dst, const void* src, std::size_t len) { (void)memcpy(dst, src, len); }
extern "C" void __aeabi_memcpy8(void* dst, const void* src, std::size_t len) { (void)memcpy(dst, src, len); }
extern "C" void __aeabi_memmove(void* dst, const void* src, std::size_t len) { (void)memmove(dst, src, len); }
extern "C" void __aeabi_memmove4(void* dst, const void* src, std::size_t len) { (void)memmove(dst, src, len); }
extern "C" void __aeabi_memmove8(void* dst, const void* src, std::size_t len) { (void)memmove(dst, src, len); }
extern "C" void __aeabi_memset(void* dst, std::size_t len, int value) { (void)memset(dst, value, len); }
extern "C" void __aeabi_memset4(void* dst, std::size_t len, int value) { (void)memset(dst, value, len); }
extern "C" void __aeabi_memset8(void* dst, std::size_t len, int value) { (void)memset(dst, value, len); }
extern "C" void __aeabi_memclr(void* dst, std::size_t len) { (void)memset(dst, 0, len); }
extern "C" void __aeabi_memclr4(void* dst, std::size_t len) { (void)memset(dst, 0, len); }
extern "C" void __aeabi_memclr8(void* dst, std::size_t len) { (void)memset(dst, 0, len); }
extern "C" [[noreturn]] void abort() { for (;;) {} }
extern "C" [[noreturn]] void exit(int) { abort(); }

extern "C" void _init() {}
extern "C" void _fini() {}
