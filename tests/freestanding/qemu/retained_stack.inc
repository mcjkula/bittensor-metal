extern "C" uint8_t __stack_top, __stack_limit;

static void measure_stack(const char *name, Inputs& inputs, void (*operation)(Inputs&)) {
    constexpr uintptr_t guard = 32;
    constexpr uint8_t pattern = 0xa5;
    uintptr_t caller;
    __asm__ volatile("mov %0, sp" : "=r"(caller));
    const auto bottom = reinterpret_cast<uintptr_t>(&__stack_limit);
    const auto top = reinterpret_cast<uintptr_t>(&__stack_top);
    REQUIRE(caller > bottom + guard && caller <= top);
    const auto end = caller - guard;
    for (auto cursor = bottom; cursor < end; ++cursor)
        *reinterpret_cast<volatile uint8_t *>(cursor) = pattern;
    observed = UINT64_C(1469598103934665603);
    operation(inputs);
    auto cursor = bottom;
    while (cursor < end && *reinterpret_cast<volatile uint8_t *>(cursor) == pattern)
        ++cursor;
    REQUIRE(cursor > bottom && cursor < end);
    std::printf("%s %zu %zu %llu\n", name, top - cursor, top - caller,
                static_cast<unsigned long long>(observed));
}

int main() {
    Inputs inputs;
    measure_stack("ordinary", inputs, [](Inputs& value) { value.transaction(value.ordinary); });
    measure_stack("preimage", inputs, [](Inputs& value) { value.transaction(value.with_preimage); });
    measure_stack("shield", inputs, [](Inputs& value) { value.shield_operation(); });
    measure_stack("order", inputs, [](Inputs& value) { value.order(); });
    measure_stack("keys", inputs, [](Inputs& value) { value.keys(); });
}
