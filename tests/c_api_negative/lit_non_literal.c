#include "bittensor.h"

BtSlice lit_requires_string_literal(void) {
  char buf[8] = "hi";
  BtSlice s = BT_LIT(buf);
  return s;
}
