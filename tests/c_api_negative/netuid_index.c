#include "bittensor_metal.h"

BittensorMetalStatus netuid_index_mismatch(const BittensorMetalNetUid *netuid,
                                           BittensorMetalNetUid *out_netuid,
                                           uint8_t *out_mecid) {
  return bittensor_metal_subtensor_mechanism_storage_index_decode(netuid, out_netuid, out_mecid);
}
