#include "bittensor_subtensor.h"

static void accept_mechid(BtSubtensorMechId value) {
  (void)value;
}

void runtime_netuid_mechid_mismatch(BtNetUid netuid) {
  accept_mechid(netuid);
}
