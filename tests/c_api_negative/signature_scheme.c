#include "bittensor.h"

BtStatus signature_scheme_mismatch(const BtEd25519Signature *signature,
                                   const BtSr25519PublicKey *public_key) {
  const BtSr25519SignInput signing = {
      .context = BT_LIT("substrate"),
      .message = BT_LIT("message"),
  };
  return bt_crypto_sr25519_verify(signature,
                                  public_key,
                                  &signing);
}
