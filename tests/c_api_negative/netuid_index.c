#include "bittensor.h"

BtStatus netuid_index_mismatch(const BtNetUid *netuid,
                               BtNetUid *out_netuid,
                               uint8_t *out_mecid) {
  return bt_subtensor_mechanism_storage_index_decode(netuid, out_netuid, out_mecid);
}
