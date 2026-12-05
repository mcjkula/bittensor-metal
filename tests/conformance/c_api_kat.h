#ifndef C_API_KAT_H
#define C_API_KAT_H

#include "bittensor_metal.h"
#include <stdio.h>
#include <string.h>

#define CHECK(condition) do { \
  if (!(condition)) { \
    fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #condition); \
    return __LINE__; \
  } \
} while (0)
#define OK(call) do { \
  const BittensorMetalStatus status = (call); \
  if (status != BITTENSOR_METAL_STATUS_OK) { \
    fprintf(stderr, "%s:%d: status %u\n", __FILE__, __LINE__, (unsigned)status); \
    return __LINE__; \
  } \
} while (0)
#define INPUT(array) BITTENSOR_METAL_SLICE((array), sizeof(array))

int scale_kat(void);
int crypto_kat(void);
int rpc_kat(void);
int evm_kat(void);
int timelock_kat(void);
int shield_kat(void);
int metadata_kat(void);
int metadata_proof_kat(const BittensorMetalMetadata *metadata);
int runtime_kat(const BittensorMetalMetadata *metadata);
int versioned_order_kat(const BittensorMetalMetadata *metadata);
int signing_transaction_kat(const BittensorMetalMetadata *metadata);
int shield_transaction_kat(const BittensorMetalMetadata *metadata);

#endif
