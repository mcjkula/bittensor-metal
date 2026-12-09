#include "bittensor_metal.h"
#include <stdio.h>

int metadata_value_cursor_next(BittensorMetalValueCursor *cursor, FILE *out) {
  BittensorMetalCursorNode node;
  BittensorMetalBool present;
  const BittensorMetalStatus status =
      bittensor_metal_metadata_value_cursor_next(cursor, &node, &present);
  if (status != BITTENSOR_METAL_STATUS_OK) return 1;
  if (present != BITTENSOR_METAL_TRUE ||
      node.value.kind != BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE) return 2;

  const BittensorMetalBitSequenceFormat format = node.value.bit_sequence_format;
  const BittensorMetalBitSequence bits = node.value.primitive_value.bit_sequence;
  const size_t width = format.store;
  for (size_t i = 0u; i < bits.bit_len; ++i) {
    const size_t position = i % width;
    const size_t numeric = format.order == BITTENSOR_METAL_BIT_ORDER_LSB0
        ? position : width - 1u - position;
    const size_t byte = (i / width) * (width / 8u) + numeric / 8u;
    const unsigned bit = (bits.bytes.ptr[byte] >> (numeric % 8u)) & 1u;
    if (fputc((int)('0' + bit), out) == EOF) return 3;
  }
  return fputc('\n', out) == EOF ? 3 : 0;
}
