#include "bittensor_subtensor.h"

BtStatus runtime_newtype_mismatch(BtSlice encoded,
                                  BtSubtensorAlphaBalance *out_value) {
  return bt_subtensor_storage_balances_total_issuance_decode(encoded, out_value);
}
