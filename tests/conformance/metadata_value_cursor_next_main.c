#include "bittensor_metal.h"
#ifdef __cplusplus
extern "C" {
#endif
#include "c_fixtures.h"
#ifdef __cplusplus
}
#endif
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int metadata_value_cursor_next(BittensorMetalValueCursor *cursor, FILE *out);

int main(void) {
  size_t cases = 0u;
  for (size_t m = 0u; m < sizeof(bit_metadata_fixtures) / sizeof(bit_metadata_fixtures[0]); ++m) {
    const BitMetadataFixture *fixture = &bit_metadata_fixtures[m];
    uint8_t *metadata_source = (uint8_t *)malloc(fixture->metadata_len);
    if (metadata_source == NULL) return 1;
    bit_metadata_copy(fixture, metadata_source);
    const BittensorMetalSlice encoded_metadata = {metadata_source, fixture->metadata_len};
    size_t required = 0u;
    const BittensorMetalMetadata *metadata = NULL;
    const BittensorMetalMutSlice empty = {NULL, 0u};
    if (bittensor_metal_metadata_init(encoded_metadata, empty, &required, &metadata)
        != BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE) return 1;
    uint8_t *workspace_bytes = (uint8_t *)malloc(required);
    if (workspace_bytes == NULL) return 1;
    const BittensorMetalMutSlice workspace = {workspace_bytes, required};
    if (bittensor_metal_metadata_init(encoded_metadata, workspace, &required, &metadata)
        != BITTENSOR_METAL_STATUS_OK) return 1;
    for (size_t v = 0u; v < sizeof(bit_sequence_fixtures) / sizeof(bit_sequence_fixtures[0]); ++v) {
      const BitSequenceFixture *row = &bit_sequence_fixtures[v];
      if (row->format.store != fixture->format.store || row->format.order != fixture->format.order) continue;
      BittensorMetalValueCursor cursor;
      if (bittensor_metal_metadata_value_cursor_type_init(metadata, fixture->type_id, row->encoded, &cursor)
          != BITTENSOR_METAL_STATUS_OK) return 1;
      FILE *out = tmpfile();
      if (out == NULL || metadata_value_cursor_next(&cursor, out) != 0) return 1;
      if (fseek(out, 0, SEEK_SET) != 0) return 1;
      uint8_t printed[130];
      const size_t count = fread(printed, 1u, sizeof(printed), out);
      if (count != row->bits.len + 1u || printed[count - 1u] != '\n' ||
          (row->bits.len != 0u && memcmp(printed, row->bits.ptr, row->bits.len) != 0) || fclose(out) != 0) return 1;
      ++cases;
    }
    free(workspace_bytes);
    free(metadata_source);
  }
  return cases == 288u ? 0 : 1;
}
