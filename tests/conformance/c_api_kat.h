#ifndef C_API_KAT_H
#define C_API_KAT_H

#include "bittensor.h"
#include <stdio.h>
#include <string.h>

#define CHECK(condition) do { \
  if (!(condition)) { \
    fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #condition); \
    return __LINE__; \
  } \
} while (0)
#define OK(call) do { \
  const BtStatus status = (call); \
  if (status != BT_STATUS_OK) { \
    fprintf(stderr, "%s:%d: status %u\n", __FILE__, __LINE__, (unsigned)status); \
    return __LINE__; \
  } \
} while (0)
#define INPUT(array) BT_SLICE((array), sizeof(array))

int scale_kat(void);
int crypto_kat(void);
int rpc_kat(void);
int evm_kat(void);
int timelock_kat(void);
int shield_kat(void);
int metadata_kat(void);
int metadata_proof_kat(const BtMetadata *metadata);
int runtime_kat(const BtMetadata *metadata);
int versioned_order_kat(const BtMetadata *metadata);
int signing_transaction_kat(const BtMetadata *metadata);
int shield_transaction_kat(const BtMetadata *metadata);

#endif
