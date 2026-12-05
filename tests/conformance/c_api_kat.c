#include "c_api_kat.h"
#include <stdio.h>

static int failed(const char *name, int result) {
  if (result == 0) return 0;
  fprintf(stderr, "%s:%d\n", name, result);
  return 1;
}

int main(void) {
  if (failed("scale_kat", scale_kat()) ||
      failed("crypto_kat", crypto_kat()) ||
      failed("rpc_kat", rpc_kat()) ||
      failed("evm_kat", evm_kat()) ||
      failed("timelock_kat", timelock_kat()) ||
      failed("shield_kat", shield_kat()) ||
      failed("metadata_kat", metadata_kat())) {
    return 1;
  }
  puts("Bittensor Metal C API KAT passed");
  return 0;
}
