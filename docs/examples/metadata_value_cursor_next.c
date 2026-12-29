#include "bittensor.h"
#include <stdio.h>

int metadata_value_cursor_next(BtValueCursor *cursor, FILE *out) {
  BtCursorNode node;
  BtBool present;
  const BtStatus status = bt_value_cursor_next(cursor, &node, &present);
  if (status != BT_STATUS_OK) return 1;
  if (present != BT_BOOL_TRUE ||
      node.value.kind != BT_VALUE_KIND_BIT_SEQUENCE) return 2;

  const BtBitSequenceFormat format = node.value.bit_sequence_format;
  const BtBitSequence bits = node.value.primitive_value.bit_sequence;
  const size_t width = format.store;
  for (size_t i = 0u; i < bits.bit_len; ++i) {
    const size_t position = i % width;
    const size_t numeric = format.order == BT_BIT_ORDER_LSB0
        ? position : width - 1u - position;
    const size_t byte = (i / width) * (width / 8u) + numeric / 8u;
    const unsigned bit = (bits.bytes.ptr[byte] >> (numeric % 8u)) & 1u;
    if (fputc((int)('0' + bit), out) == EOF) return 3;
  }
  return fputc('\n', out) == EOF ? 3 : 0;
}
