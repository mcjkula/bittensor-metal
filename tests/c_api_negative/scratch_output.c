#include "bittensor.h"

BtStatus transpose_scratch_and_output(
    const BtShieldEncapsulationKey *key,
    BtSlice plaintext,
    const BtShieldEncryptSeed *seed,
    BtScratch scratch,
    BtMutSlice output,
    size_t *written) {
  return bt_shield_encrypt(
      key, plaintext, seed, output, scratch, written);
}
