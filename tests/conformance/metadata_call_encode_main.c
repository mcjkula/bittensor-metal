#include "bittensor_metal.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

BittensorMetalStatus metadata_add_stake_encode(
    const BittensorMetalMetadata *metadata,
    BittensorMetalMutSlice out,
    size_t *out_written);

int main(int argc, char **argv) {
  uint8_t encoded[524288];
  if (argc != 2) {
    return 1;
  }
  FILE *file = fopen(argv[1], "rb");
  if (file == NULL) {
    return 1;
  }
  const size_t encoded_len = fread(encoded, 1u, sizeof(encoded), file);
  if (fclose(file) != 0 || encoded_len == 0u || encoded_len == sizeof(encoded)) {
    return 1;
  }

  size_t required = 0u;
  const BittensorMetalMetadata *metadata = NULL;
  const BittensorMetalMutSlice no_workspace = {NULL, 0u};
  BittensorMetalStatus status = bittensor_metal_metadata_init(
      BITTENSOR_METAL_SLICE(encoded, encoded_len),
      no_workspace,
      &required,
      &metadata);
  if (status != BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE) {
    return 1;
  }
  uint8_t *workspace = (uint8_t *)malloc(required);
  if (workspace == NULL) {
    return 1;
  }
  const BittensorMetalMutSlice workspace_slice = {workspace, required};
  status = bittensor_metal_metadata_init(BITTENSOR_METAL_SLICE(encoded, encoded_len),
                                         workspace_slice,
                                         &required,
                                         &metadata);
  size_t output_required = 0u;
  if (status == BITTENSOR_METAL_STATUS_OK) {
    const BittensorMetalMutSlice no_output = {NULL, 0u};
    status = metadata_add_stake_encode(metadata, no_output, &output_required);
  }
  uint8_t *output = NULL;
  if (status == BITTENSOR_METAL_STATUS_OK) {
    output = (uint8_t *)malloc(output_required);
    if (output == NULL) {
      free(workspace);
      return 1;
    }
    const BittensorMetalMutSlice output_slice = {output, output_required};
    size_t output_written = 0u;
    status = metadata_add_stake_encode(metadata, output_slice, &output_written);
    static const uint8_t expected[44] = {
        7u, 2u, 0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, 9u, 10u, 11u, 12u, 13u,
        14u, 15u, 16u, 17u, 18u, 19u, 20u, 21u, 22u, 23u, 24u, 25u, 26u, 27u,
        28u, 29u, 30u, 31u, 1u, 0u, 0u, 202u, 154u, 59u, 0u, 0u, 0u, 0u};
    if (status == BITTENSOR_METAL_STATUS_OK &&
        (output_required != sizeof(expected) || output_written != output_required ||
         memcmp(output, expected, sizeof(expected)) != 0)) {
      status = BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH;
    }
  }
  free(output);
  free(workspace);
  return status == BITTENSOR_METAL_STATUS_OK ? 0 : 1;
}
