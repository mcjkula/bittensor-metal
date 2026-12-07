#include "bittensor_metal.h"

#include "pico/stdio.h"
#include "pico/stdio_usb.h"
#include "pico/stdlib.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

__attribute__((section(".bittensor_metal_identity"), used))
static const char firmware_identity[] = PICO_BUILD_ID ":" PICO_SOURCE_SHA256;

static const uint8_t context[] = "substrate";
static const uint8_t message[] = "bittensor";
static const BittensorMetalSr25519PublicKey public_expected = {{
    0x18, 0x9d, 0xac, 0x29, 0x29, 0x6d, 0x31, 0x81,
    0x4d, 0xc8, 0xc5, 0x6c, 0xf3, 0xd3, 0x6a, 0x05,
    0x43, 0x37, 0x2b, 0xba, 0x75, 0x38, 0xfa, 0x32,
    0x2a, 0x4a, 0xeb, 0xfe, 0xbc, 0x39, 0xe0, 0x56,
}};
static const BittensorMetalSr25519Signature signature_expected = {{
    0x1e, 0x3b, 0x40, 0x53, 0x6a, 0x43, 0xe1, 0x7a,
    0x82, 0x3b, 0x5d, 0x37, 0x07, 0xde, 0xf7, 0x2c,
    0xfd, 0x7b, 0x7c, 0x9d, 0x9f, 0x87, 0xcc, 0xfd,
    0x81, 0x02, 0x5b, 0x77, 0x5b, 0x6d, 0x24, 0x01,
    0x6a, 0xa8, 0xe8, 0xe6, 0xca, 0xdb, 0x7d, 0x7f,
    0x35, 0x16, 0xf0, 0x8f, 0xe1, 0x49, 0x15, 0xde,
    0x55, 0x6e, 0x5c, 0x82, 0x62, 0x88, 0x35, 0x8c,
    0x05, 0xc2, 0xd8, 0xb7, 0x35, 0x5c, 0x61, 0x87,
}};

static bool all_zero(const uint8_t *bytes, size_t length) {
  uint8_t value = 0;
  for (size_t index = 0; index < length; ++index) value |= bytes[index];
  return value == 0;
}

static bool verify_sr25519(void) {
  BittensorMetalSr25519MiniSecret mini_secret = {{
      1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
      1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
  }};
  BittensorMetalSr25519SigningEntropy entropy = {{7}};
  BittensorMetalSr25519Keypair keypair;
  BittensorMetalSr25519PublicKey public_key;
  BittensorMetalSr25519Signature signature;
  const BittensorMetalSr25519SignInput signing = {
      {context, sizeof(context) - 1u},
      {message, sizeof(message) - 1u},
  };

  const bool valid =
      bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
          &mini_secret, &keypair) == BITTENSOR_METAL_STATUS_OK &&
      bittensor_metal_crypto_sr25519_public_key(&keypair, &public_key) ==
          BITTENSOR_METAL_STATUS_OK &&
      memcmp(&public_key, &public_expected, sizeof(public_key)) == 0 &&
      bittensor_metal_crypto_sr25519_sign(&keypair, &signing, &entropy,
                                         &signature) ==
          BITTENSOR_METAL_STATUS_OK &&
      memcmp(&signature, &signature_expected, sizeof(signature)) == 0 &&
      bittensor_metal_crypto_sr25519_verify(&signature, &public_key, &signing) ==
          BITTENSOR_METAL_STATUS_OK;

  const BittensorMetalStatus keypair_cleared =
      bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){
          (uint8_t *)&keypair, sizeof(keypair)});
  const BittensorMetalStatus entropy_cleared =
      bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){
          (uint8_t *)&entropy, sizeof(entropy)});
  const BittensorMetalStatus mini_secret_cleared =
      bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){
          (uint8_t *)&mini_secret, sizeof(mini_secret)});
  const bool cleared =
      keypair_cleared == BITTENSOR_METAL_STATUS_OK &&
      entropy_cleared == BITTENSOR_METAL_STATUS_OK &&
      mini_secret_cleared == BITTENSOR_METAL_STATUS_OK &&
      all_zero(keypair.bytes, sizeof(keypair.bytes)) &&
      all_zero(entropy.bytes, sizeof(entropy.bytes)) &&
      all_zero(mini_secret.bytes, sizeof(mini_secret.bytes));
  return valid && cleared;
}

int main(void) {
  stdio_init_all();
  while (!stdio_usb_connected()) tight_loop_contents();
  sleep_ms(100);

  const bool completed = verify_sr25519();
  printf("{\"schema\":1,\"completed\":%s,\"build_id\":\"%.*s\","
         "\"source_sha256\":\"%s\",\"board\":\"Raspberry Pi Pico 2\","
         "\"mcu\":\"RP2350\",\"core\":\"Cortex-M33\","
         "\"abi\":\"softfp/eabi\",\"case\":\"sr25519_c_abi\"}\n",
         completed ? "true" : "false", 64, firmware_identity,
         PICO_SOURCE_SHA256);
  stdio_flush();
  if (!completed) return 1;
  for (;;) tight_loop_contents();
}
