#include "bittensor.h"

BtStatus btauth_signature_mismatch(const BtEd25519Signature *signature,
                                   BtMutSlice out,
                                   size_t *out_written) {
  return bt_rpc_btauth_headers_sr25519_encode(0u,
                                              BT_LIT("sender"),
                                              NULL,
                                              signature,
                                              out,
                                              out_written);
}
