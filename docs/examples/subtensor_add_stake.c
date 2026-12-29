#include "bittensor_subtensor.h"

#include <string.h>

int main(void) {
  BtSubtensorAddStakeArgs args;
  memset(&args, 0, sizeof args);
  args.netuid.value = 1u;
  args.amount_staked.value = UINT64_C(1000000000);

  uint8_t call[BT_SUBTENSOR_ADD_STAKE_BYTES];
  return bt_subtensor_call_add_stake_encode(&args, call) == BT_STATUS_OK
             ? 0
             : 1;
}
