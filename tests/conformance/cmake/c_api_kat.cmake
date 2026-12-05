set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

set(BITTENSOR_METAL_C_KAT_SOURCES
  ${CMAKE_CURRENT_LIST_DIR}/../c_api_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../scale_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../crypto_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../rpc_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../evm_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../timelock_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../shield_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../metadata_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../metadata_proof_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../runtime_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../versioned_order_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../signing_transaction_kat.c
  ${CMAKE_CURRENT_LIST_DIR}/../shield_transaction_kat.c
  ${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c)
