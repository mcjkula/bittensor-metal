#include "bittensor_metal.h"

BittensorMetalStatus signature_scheme_mismatch(const BittensorMetalEd25519Signature *signature,
                                               const BittensorMetalSr25519PublicKey *public_key) {
  const BittensorMetalSr25519SignInput signing = {
      .context = BITTENSOR_METAL_LIT("substrate"),
      .message = BITTENSOR_METAL_LIT("message"),
  };
  return bittensor_metal_crypto_sr25519_verify(signature,
                                               public_key,
                                               &signing);
}
