#include "hardware/clocks.h"
#include "hardware/watchdog.h"
#include "pico/stdio.h"
#include "pico/stdio_usb.h"
#include "pico/stdlib.h"

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

__attribute__((section(".bittensor_metal_identity"), used))
static const char firmware_identity[] = PICO_BUILD_ID ":" PICO_SOURCE_SHA256;

extern const char *metal_ct_run(uint32_t count, uint64_t seed, uint32_t *checked);

static void __attribute__((noreturn)) fail(const char *message) {
  printf("{\"error\":\"%s\"}\n", message);
  stdio_flush();
  for (;;) tight_loop_contents();
}

void metal_ct_row(const char *name, size_t length, size_t count) {
  printf("row %.*s %zu\n", (int)length, name, count);
  watchdog_update();
}

void metal_ct_sample(uint8_t class, const uint8_t encoded[8]) {
  putchar(class);
  for (size_t index = 0; index < 8; ++index) putchar(encoded[index]);
  watchdog_update();
}

int main(void) {
  set_sys_clock_khz(150000, true);
  stdio_init_all();
  stdio_set_translate_crlf(&stdio_usb, false);
  while (!stdio_usb_connected()) tight_loop_contents();
  uint32_t count;
  uint64_t seed;
  if (scanf("%" SCNu32 " %" SCNu64, &count, &seed) != 2) fail("InvalidArguments");
  volatile uint32_t *const demcr = (volatile uint32_t *)0xe000edfc;
  volatile uint32_t *const ctrl = (volatile uint32_t *)0xe0001000;
  volatile uint32_t *const counter = (volatile uint32_t *)0xe0001004;
  *demcr |= 1u << 24;
  *counter = 0;
  *ctrl |= 1u;
  const uint32_t before = *counter;
  busy_wait_us_32(1);
  if (clock_get_hz(clk_sys) != 150000000u || get_core_num() != 0 || *counter == before)
    fail("InvalidClock");
  if (count != 0)
    printf("{\"build_id\":\"%.*s\",\"samples_per_row\":%" PRIu32 ",\"seed\":%" PRIu64 "}\n",
           64, firmware_identity, count, seed);
  watchdog_enable(8000, true);
  uint32_t checked = 0;
  const char *failure = metal_ct_run(count, seed, &checked);
  watchdog_disable();
  if (failure != NULL) fail(failure);
  printf("{\"schema\":1,\"completed\":true,\"program\":\"%s\",\"build_id\":\"%.*s\","
         "\"source_sha256\":\"%s\",\"samples_per_row\":%" PRIu32 ","
         "\"functional_cases\":%" PRIu32 "}\n",
         PICO_CT_PROGRAM, 64, firmware_identity, PICO_SOURCE_SHA256, count, checked);
  stdio_flush();
  for (;;) tight_loop_contents();
}
