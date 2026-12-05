#include "bittensor_metal.h"

BittensorMetalStatus btauth_signature_mismatch(const BittensorMetalEd25519Signature *signature,
                                               BittensorMetalMutSlice out,
                                               size_t *out_written) {
  return bittensor_metal_rpc_btauth_headers_sr25519_encode(0u,
                                                           BITTENSOR_METAL_LIT("sender"),
                                                           NULL,
                                                           signature,
                                                           out,
                                                           out_written);
}
