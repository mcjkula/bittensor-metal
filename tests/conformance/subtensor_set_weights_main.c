#include "bittensor_metal_node_subtensor.h"

#include <stdlib.h>
#include <string.h>

BittensorMetalStatus subtensor_set_weights_encode(BittensorMetalMutSlice out,
                                                  size_t *out_written);

int main(void) {
  static const uint8_t expected[] = {
      7u, 0u, 1u, 0u, 8u, 1u, 0u, 2u, 0u, 8u, 100u,
      0u, 200u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u,
  };
  size_t required = 0u;
  BittensorMetalMutSlice out = {NULL, 0u};
  BittensorMetalStatus status = subtensor_set_weights_encode(out, &required);
  if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL ||
      required != sizeof(expected)) {
    return 1;
  }
  uint8_t *encoded = (uint8_t *)malloc(required);
  if (encoded == NULL) {
    return 1;
  }
  out.ptr = encoded;
  out.len = required;
  size_t written = 0u;
  status = subtensor_set_weights_encode(out, &written);
  const int result = status == BITTENSOR_METAL_STATUS_OK &&
                             written == required &&
                             memcmp(encoded, expected, sizeof(expected)) == 0
                         ? 0
                         : 1;
  free(encoded);
  return result;
}
