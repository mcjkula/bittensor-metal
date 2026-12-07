#include "hardware/watchdog.h"

#include <stddef.h>
#include <stdint.h>
#include <string.h>

extern void metal_ct_row(const char *name, size_t length, size_t count);
extern void metal_ct_sample(uint8_t sample_class, const uint8_t encoded[8]);

extern size_t bittensor_metal_ct_session_len(void);
extern size_t bittensor_metal_ct_session_align(void);
extern size_t bittensor_metal_ct_row_count(uint32_t program);
extern uint32_t bittensor_metal_ct_row_name(
    uint32_t program, size_t index, const uint8_t **out_name, size_t *out_len);
extern uint32_t bittensor_metal_ct_session_init(void *storage, size_t storage_len, uint64_t seed);
extern uint32_t bittensor_metal_ct_session_wipe(void *storage, size_t storage_len);
extern uint32_t bittensor_metal_ct_draw_class(
    void *storage, size_t storage_len, uint8_t *out_class);
extern uint32_t bittensor_metal_ct_prepare(
    void *storage, size_t storage_len, uint32_t program, size_t index, uint8_t sample_class);
extern uint32_t bittensor_metal_ct_run(
    void *storage, size_t storage_len, uint32_t program, size_t index, uint8_t sample_class);

enum {
  METAL_CT_PROGRAM_TIMELOCK = 0u,
  METAL_CT_PROGRAM_RISTRETTO = 1u,
  METAL_CT_PROGRAM_ML_KEM = 2u,
  METAL_CT_SESSION_CAPACITY = 65536u
};

static _Alignas(16) uint8_t ct_session_storage[METAL_CT_SESSION_CAPACITY];

static inline uint32_t read_primask(void) {
  uint32_t mask = 0;
  __asm__ volatile("mrs %0, primask" : "=r"(mask) : : "memory");
  return mask;
}

static inline void write_primask(uint32_t mask) {
  __asm__ volatile("msr primask, %0" : : "r"(mask) : "memory");
}

static inline uint32_t dwt_cyccnt(void) {
  return *(volatile uint32_t *)0xe0001004u;
}

static uint64_t cycles_to_ns(uint32_t cycles) {
  return ((uint64_t)cycles * 20u) / 3u;
}

static void encode_u64_le(uint8_t out[8], uint64_t value) {
  for (size_t i = 0; i < 8u; ++i) {
    out[i] = (uint8_t)((value >> (8u * i)) & 0xffu);
  }
}

static const char *check_clock(void) {
  const uint32_t original = read_primask();
  for (uint32_t mask = 0; mask <= 1u; ++mask) {
    write_primask(mask);
    watchdog_update();
    const uint32_t saved = read_primask();
    __asm__ volatile("cpsid i" : : : "memory");
    const uint32_t start = dwt_cyccnt();
    __asm__ volatile("nop\nnop\nnop\nnop" : : : "memory");
    const uint32_t elapsed = dwt_cyccnt() - start;
    write_primask(saved);
    if (elapsed == 0u) {
      write_primask(original);
      return "ClockDidNotAdvance";
    }
    if (read_primask() != mask) {
      write_primask(original);
      return "ClockMaskNotRestored";
    }
  }
  write_primask(original);
  return NULL;
}

static uint32_t select_program(void) {
  if (strcmp(PICO_CT_PROGRAM, "timelock") == 0) return METAL_CT_PROGRAM_TIMELOCK;
  if (strcmp(PICO_CT_PROGRAM, "ristretto") == 0) return METAL_CT_PROGRAM_RISTRETTO;
  if (strcmp(PICO_CT_PROGRAM, "ml_kem") == 0) return METAL_CT_PROGRAM_ML_KEM;
  return UINT32_MAX;
}

const char *metal_ct_run(uint32_t count, uint64_t seed, uint32_t *checked) {
  *checked = 0u;
  const char *clock_error = check_clock();
  if (clock_error != NULL) return clock_error;

  const uint32_t program = select_program();
  if (program == UINT32_MAX) return "UnknownProgram";

  const size_t required = bittensor_metal_ct_session_len();
  const size_t align = bittensor_metal_ct_session_align();
  if (required == 0u || required > sizeof(ct_session_storage) || align > 16u) {
    return "SessionStorageTooSmall";
  }

  if (bittensor_metal_ct_session_init(ct_session_storage, sizeof(ct_session_storage), seed) != 0u) {
    return "SessionInitFailed";
  }

  const size_t row_count = bittensor_metal_ct_row_count(program);
  const char *failure = NULL;

  if (count == 0u) {
    uint32_t cases = 0u;
    for (size_t row = 0; row < row_count && failure == NULL; ++row) {
      for (uint8_t cls = 0u; cls < 2u; ++cls) {
        if (bittensor_metal_ct_prepare(
                ct_session_storage, sizeof(ct_session_storage), program, row, cls) != 0u) {
          failure = "PrepareFailed";
          break;
        }
        watchdog_update();
        if (bittensor_metal_ct_run(
                ct_session_storage, sizeof(ct_session_storage), program, row, cls) != 0u) {
          failure = "RunFailed";
          break;
        }
        cases += 1u;
      }
    }
    *checked = cases;
  } else {
    for (size_t row = 0; row < row_count && failure == NULL; ++row) {
      const uint8_t *name = NULL;
      size_t name_len = 0u;
      if (bittensor_metal_ct_row_name(program, row, &name, &name_len) != 0u) {
        failure = "RowNameFailed";
        break;
      }
      metal_ct_row((const char *)name, name_len, (size_t)count);
      for (uint32_t sample = 0u; sample < count; ++sample) {
        uint8_t cls = 0u;
        if (bittensor_metal_ct_draw_class(ct_session_storage, sizeof(ct_session_storage), &cls) !=
            0u) {
          failure = "DrawClassFailed";
          break;
        }
        if (bittensor_metal_ct_prepare(
                ct_session_storage, sizeof(ct_session_storage), program, row, cls) != 0u) {
          failure = "PrepareFailed";
          break;
        }
        watchdog_update();
        const uint32_t saved = read_primask();
        __asm__ volatile("cpsid i" : : : "memory");
        const uint32_t start = dwt_cyccnt();
        const uint32_t status = bittensor_metal_ct_run(
            ct_session_storage, sizeof(ct_session_storage), program, row, cls);
        const uint32_t cycles = dwt_cyccnt() - start;
        write_primask(saved);
        if (status != 0u) {
          failure = "RunFailed";
          break;
        }
        uint8_t encoded[8];
        encode_u64_le(encoded, cycles_to_ns(cycles));
        metal_ct_sample(cls, encoded);
      }
    }
  }

  (void)bittensor_metal_ct_session_wipe(ct_session_storage, sizeof(ct_session_storage));
  return failure;
}
