#include "bittensor_metal.h"

BittensorMetalStatus transpose_scratch_and_output(
    const BittensorMetalShieldEncapsulationKey *key,
    BittensorMetalSlice plaintext,
    const BittensorMetalShieldEncryptSeed *seed,
    BittensorMetalScratch scratch,
    BittensorMetalMutSlice output,
    size_t *written) {
  return bittensor_metal_shield_encrypt(
      key, plaintext, seed, output, scratch, written);
}
