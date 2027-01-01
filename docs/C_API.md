# C interface

[`include/bittensor.h`](../include/bittensor.h) declares the base C11/C++17 API
(533 exports, 244 types, 77 grouped `BT_STATUS_*` codes).

- Functions use `bt_*`, types `Bt*`, macros `BT_*`.
- Version macros: `BT_VERSION_{MAJOR,MINOR,PATCH}` and `BT_VERSION_STRING`;
  runtime queries: `const char *bt_version(void)` and
  `const char *bt_status_name(BtStatus)` (static NUL-terminated strings;
  `bt_status_name` returns `NULL` for unknown codes).
- Linkage macros: define `BT_STATIC` for explicit static linkage. Windows
  defaults to static linkage; define `BT_DLL` when importing a Windows DLL
  (`BT_BUILDING_DLL` when building one).
- Struct definitions contain zero `reserved` padding fields.
- Library installation, CMake, and pkg-config live in
  [Getting started](GETTING_STARTED.md#install-cc-libraries).

## Memory, slices, and scratch

Metal never allocates. The caller supplies all input, output, scratch, cursor,
and metadata workspace buffers.

| Carrier | Meaning |
|---|---|
| `BtSlice` | Borrowed read-only bytes (`ptr`, `len`). Not NUL-terminated. `NULL` is valid only when `len == 0`. |
| `BtMutSlice` | Caller-owned writable bytes (`ptr`, `len`). |
| `BtScratch` | Transient per-call workspace (`ptr`, `len`). Distinct type so it cannot be swapped with output. |
| Helper macros | `BT_SLICE`, `BT_MUT_SLICE`, `BT_SCRATCH`, `BT_LIT`, `BT_ARRAY`, `BT_MUT_ARRAY`, `BT_SCRATCH_ARRAY` (type-checked via `_Generic` in C11 and `bt::*` overloads in C++17, including `std::string_view` and `std::array<uint8_t, N>`). |
| Typed slices (`Bt<T>Slice` / `MutSlice`) | Pointer (`ptr`) + element count (`len`) for typed SCALE sequences. |
| Nominal byte structs | One-field structs (`BtAccountId32`, `BtH160`, `BtH256`, `BtU128`, `BtI128`, `BtU256`, `BtI256`, keys, signatures, `BtNetUid`, `BtNetUidStorageIndex`, `BtUid`, `BtWeight`) so mismatched types fail compilation. C++17 defines `==` and `!=` on value carriers. |
| Fixed byte arrays (`uint8_t[N]`) | Passed as pointers; `NULL` returns `BT_STATUS_INVALID_ARGUMENT`. |
| Opaque cursors | Fixed 8-byte-aligned storage (`BT_ALIGN(8)`); declare directly on the stack and pass by pointer. |

### Calling rules

- **No aliasing:** writable outputs, scratch, and workspaces must not overlap
  each other or any input read/retained by the call (returns
  `BT_STATUS_OVERLAPPING_RANGES`).
- **Uninitialized buffers allowed:** outputs, scratch, and workspaces do not
  need prior zero-initialization.
- **Failure atomicity:** a failing call leaves published outputs untouched
  except where documented to write a required byte count or diagnostic
  out-parameter (such as `out_error_field` on `bt_metadata_value_encode`);
  scratch contents on failure are unspecified, though secrets are still wiped.
- **Runtime scratch and workspace sizing:** query required scratch and
  workspace sizes/alignments at runtime via `bt_*_scratch_{len,align}()` and
  `bt_*_workspace_align()` (and `bt_subtensor_hashed_message_scratch_len` for
  message-length-dependent scratch). Sizing is exported as functions rather
  than header macros so callers remain ABI-compatible across shared-library
  updates. `bt_shield_encapsulation_key_validate`,
  `bt_shield_decapsulation_key_validate`, and `bt_shield_transaction_init`
  require no scratch buffer.
- **Optionals:** `BtBool` accepts only `BT_BOOL_FALSE` (`0u`) or
  `BT_BOOL_TRUE` (`1u`). For optional borrowed names (`field_name`,
  `variant_name`, `type_name`), `{NULL, 0}` means absent while `{non_null, 0}`
  means present and empty.
- **Wide integers:** SCALE integers up to 64 bits use native C integers; 128-
  and 256-bit integers use little-endian byte arrays (`BtU128`, `BtI128`,
  `BtU256`, `BtI256`; two's complement when signed).

### Quick example: sr25519 sign and verify

```c
#include "bittensor.h"

BtStatus sign_and_verify(const BtSr25519MiniSecret *mini_secret,
                         const BtSr25519SigningEntropy *entropy) {
  BtSr25519Keypair keypair;
  BtSr25519PublicKey pubkey;
  BtSr25519Signature sig;
  const BtSr25519SignInput input = {
      BT_LIT(BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT),
      BT_LIT("hello bittensor"),
  };

  BtStatus status = bt_crypto_sr25519_keypair_from_mini_secret(mini_secret, &keypair);
  if (status == BT_STATUS_OK) {
    status = bt_crypto_sr25519_public_key(&keypair, &pubkey);
  }
  if (status == BT_STATUS_OK) {
    status = bt_crypto_sr25519_sign(&keypair, &input, entropy, &sig);
  }
  if (status == BT_STATUS_OK) {
    status = bt_crypto_sr25519_verify(&sig, &pubkey, &input);
  }

  BtStatus wipe = bt_crypto_zeroize(BT_MUT_SLICE((uint8_t *)&keypair, sizeof keypair));
  return status != BT_STATUS_OK ? status : wipe;
}
```

## Status codes and two-pass sizing

Fallible functions return `BtStatus` (`BT_STATUS_OK` on success). The 77 codes
are grouped by domain: general (`0..7`), SCALE (`10..11`), crypto (`20..24`),
timelock (`30..36`), MEV Shield (`40..46`), metadata (`50..58`), runtime
(`60..72`), EVM (`80..83`), JSON-RPC (`90..94`), and Subtensor (`100..116`).
Call `bt_status_name(status)` to map any valid code to its `BT_STATUS_*` name.

- **One-shot encoders:** passing `{NULL, 0}` output returns
  `BT_STATUS_OUTPUT_TOO_SMALL` and writes the exact required size into
  `*out_written` (or `BT_STATUS_OK` with `0` for legitimately empty outputs).
  EVM signing returns a conservative upper bound for zero capacity without
  reading the private key; any nonzero capacity signs and reports the exact
  size.
- **Metadata, proof, and signing constructors:** pass `{NULL, 0}` workspace
  (and optional `NULL` handle/scratch) to receive the exact workspace
  requirement with `BT_STATUS_INSUFFICIENT_WORKSPACE`, then re-call with an
  aligned workspace of that size.
- **Value encoder cursor:** initialize with `{NULL, 0}` output to measure, push
  all values, and finalize to get `required` (tracking the maximum across
  storage-key staging pushes), then reinitialize with that capacity:

```c
size_t required = 0u;
uint32_t error_field = 0u;
BtValueEncoderCursor encoder;
BtStatus status = bt_metadata_value_encoder_cursor_call_init(
    metadata, &call, BT_MUT_SLICE(NULL, 0u), &encoder);
if (status != BT_STATUS_OK) return status;
/* Push call arguments, returning on any error. */
status = bt_metadata_value_encode(&encoder, &required, &error_field);
```

- **Proof error groupings:** `BT_STATUS_METADATA_MALFORMED` (bad
  envelope/nodes/geometry), `BT_STATUS_METADATA_PROOF_INCOMPLETE` (missing type
  closure), `BT_STATUS_RUNTIME_METADATA_MISMATCH` (schema mismatch),
  `BT_STATUS_METADATA_HASH_MISMATCH` (digest mismatch),
  `BT_STATUS_METADATA_STORAGE_ABSENT` (valid trie non-inclusion proof—never
  returned on malformed proofs).

## Metadata, cursors, and typed encoding

- **`bt_metadata_init`** borrows both the encoded V15/V16 metadata bytes and
  the aligned workspace. Keep both pinned and unchanged for the handle's
  lifetime; copying the handle struct does not clone a valid handle.
- **Unified value cursor (`BtValueCursor`):** `bt_value_cursor_next`,
  `bt_value_cursor_next_many`, and `bt_value_cursor_skip` stream SCALE values
  without allocating a tree across cursors opened from `BtMetadata`,
  `BtMetadataProofTransaction`, `BtMetadataProofValue`,
  `BtSubtensorSigningTransaction`, `BtSubtensorVersionedOrder`, and
  `BtShieldTransaction`. `node.encoded` covers only that node's header or leaf
  bytes. Accept a value only after `bt_value_cursor_next` sets
  `out_has_value = BT_BOOL_FALSE` or `bt_value_cursor_next_many` sets
  `out_done = BT_BOOL_TRUE` (a malformed suffix can fail after earlier nodes
  were yielded).
- **Unified type-path cursor (`BtTypePathCursor`):** `bt_type_path_cursor_next`
  yields borrowed scale-info path segments one at a time across metadata, proof,
  call-preimage, and shield owners.
- **Bit sequences:** `BT_VALUE_KIND_BIT_SEQUENCE` nodes publish
  `bit_sequence_format` (`store` = 8/16/32/64, `order` = `BT_BIT_ORDER_LSB0` /
  `BT_BIT_ORDER_MSB0`) alongside canonical little-endian packed bytes and exact
  bit count. See
  [`docs/examples/metadata_value_cursor_next.c`](examples/metadata_value_cursor_next.c).
- **Typed value encoder:** `BtValueEncoderCursor` exposes the eight scale-info
  pushes (`composite_push`, `variant_push`, `sequence_push`, `array_push`,
  `tuple_push`, `primitive_push`, `compact_push`, `bit_sequence_push`) plus
  `bytes_push` (`[N]u8`) and `encoded_push` (validates and copies an already
  SCALE-encoded subtree). See
  [`docs/examples/metadata_call_encode.c`](examples/metadata_call_encode.c).

## Extrinsics and signatures

Signed extrinsic encoders are split by signature scheme:

```text
bt_runtime_signed_extrinsic_ed25519_encode
bt_runtime_signed_extrinsic_sr25519_encode
bt_runtime_signed_extrinsic_ecdsa_encode
bt_runtime_signed_extrinsic_raw_encode
```

Local sign-and-encode helpers are `bt_runtime_extrinsic_{ed25519,sr25519,ecdsa}_sign`.

- Classical functions encode `MultiAddress::Id` (v4, extension version 0) with
  Substrate's 256-byte BLAKE2b-256 payload shortening rule.
- `bt_runtime_signed_extrinsic_raw_encode` encodes `MultiAddress::Raw` carrying
  custom authorization proofs (`106` B Hashed v1, `1,669` B Falcon-512,
  `3,179` B Falcon-1024, or `5,367` B ML-DSA-65) over streaming unshortened
  payloads up to 16 MiB. `bt_runtime_raw_address_tag` resolves the `Raw`
  variant index from metadata.
- Subtensor `v607` `SubtensorSignature` (`3..=8`) signed v4 extrinsics use
  `bt_subtensor_pq_keys_extrinsic_*_encode` (always `MultiAddress::Id`).
- Bare encoding uses v4 when declared, else v5. Extrinsic decoding accepts Bare
  v4/v5 (`0x04`/`0x05`), Signed v4 (`0x84`, `Id` and `Raw`), and General v5
  (`0x45`, extension version 0).

## Retained Subtensor construction

Designed for offline and hardware signers: a host builds a compact RFC-0078
proof (`bt_metadata_proof_encode` or `bt_shield_proof_encode`), and the signer
validates, reviews, and signs without holding full metadata.

1. **Proof transaction (`bt_metadata_proof_transaction_init`):** validates
   call, explicit/implicit extensions, and RFC-0078 proof; binds the
   reconstructed metadata digest into `CheckMetadataHash`.
2. **Signing transaction (`bt_subtensor_signing_transaction_init`):** takes
   ownership from the proof transaction, requires canonical mode-1
   `CheckMetadataHash` with `Some(digest)`, resolves `MultiAddress` and
   `MultiSignature`/`SubtensorSignature`, validates the mortal header plus
   `System.LastRuntimeUpgrade` (or immortal `CheckGenesis`), and verifies
   optional Multisig/Proxy call preimages (all 9 `call_hash` calls including
   `*_safe`).
3. **MEV Shield (`bt_shield_transaction_init` / `bt_shield_transaction_init_for`):**
   takes ownership of an inner `BtSubtensorSigningTransaction` with no scratch
   buffer (`_init` for classical schemes, `_init_for` for explicit
   `BT_SHIELD_AUTHORIZATION_*` inner/outer modes including ML-DSA-65).
   Authenticates outer extensions, header, `MevShield.NextKey`, and
   `NextKeyExpiresAt`, enforcing `32,768` B (`submit_encrypted`) and `8,192` B
   (`store_encrypted`) limits plus `MAX_SHIELD_ERA_PERIOD = 8`.
   - *Classical:* construct signing messages and pass external signatures to
     `bt_shield_transaction_*_encrypt` and
     `bt_shield_encrypted_transaction_*_in_place_encode`.
   - *ML-DSA-65:* use `bt_shield_transaction_inner_mldsa65_sign`,
     `bt_shield_transaction_mldsa65_encrypt`,
     `bt_shield_encrypted_transaction_outer_mldsa65_sign`, and
     `bt_shield_encrypted_transaction_mldsa65_in_place_encode`.
   - Use `bt_shield_transaction_bounds_for` for profile sizing and
     `bt_shield_transaction_validate_successor_authority` for same-account
     rotation checks.
4. **Versioned order (`bt_subtensor_versioned_order_init`):** binds a
   `BtMetadataProofValue` to `VersionedOrder::V1`/`V2` (rejects netuid 0 with
   `BT_STATUS_SUBTENSOR_INVALID_NETUID`). Construct the signing message or
   payload for raw/wrapped/readable form and pass an external signature to
   `bt_subtensor_versioned_order_multisignature_*_encode`.
   `VersionedOrder::Authorized` is never detached-signed; use
   `bt_subtensor_versioned_order_authorized_order_id` and
   `bt_subtensor_versioned_order_authorized_approval_commitment`.

### Ownership, consumption, and link isolation

- Retained cursors (`BtValueCursor`, `BtTypePathCursor`,
  `BtSubtensorCallPreimageCursor`) are copyable and validate owner state on
  every step.
- Terminal encoding verifies the signature before writing and consumes the
  handle chain; all copies thereafter return `BT_STATUS_CONSUMED`. Failure
  preserves ownership and outputs.
- Terminal outputs may overlap consumed request inputs (e.g. proof or order
  bytes), never retained workspace or signature inputs.
- Post-quantum/hashed in-place encoders (`*_in_place_encode`), retained
  `bt_subtensor_signing_transaction_mldsa65_sign`, and Shield ML-DSA-65 exports
  are separate link-isolated symbols so classical links retain `0 B` of
  post-quantum code. Query ordinary extrinsic sizes with
  `bt_subtensor_signing_transaction_profile_extrinsic_len`; ML-DSA-65 signing
  writes fixed `BtSubtensorMlDsa65SignerAddress` (`5,367` B); Shield final
  capacity comes from `BtShieldTransactionMeasurement::final_extrinsic_max` or
  a `BT_STATUS_OUTPUT_TOO_SMALL` probe.

See [Safety](SAFETY.md#trust-boundary) for what these proofs guarantee and what
remains application policy.

## Post-quantum crypto and authorization

| Family | Exports | Notes |
|---|---|---|
| ML-DSA-65 / ML-DSA-44 / ML-DSA-87 (FIPS 204) | `bt_crypto_mldsa65_*`, `bt_crypto_mldsa44_*`, `bt_crypto_mldsa87_*` | Caller scratch (`_len`/`_align`), Subtensor consensus XOF bounds (`<= 894` B `RejNTTPoly`, `<= 221` B `SampleInBall`), `verify_mu`; ML-DSA-87 exports verification (`compute_tr`, `compute_mu`, `verify`, `verify_mu`). |
| SLH-DSA-SHAKE-128s (FIPS 205) | `bt_crypto_slhdsa_shake128s_*` | Pure-mode deterministic and hedged signing (`7,856` B sig), iterative zero-recursion treehash, zero caller scratch. |
| NIST P-384 (`secp384r1`) | `bt_crypto_p384_*` | Constant-time 6-limb Montgomery arithmetic, 49-byte compressed SEC1 public keys, RFC 6979 HMAC-SHA-384 low-S ECDSA (`96` B sig), zero caller scratch. |
| Falcon-512 / 1024 | `bt_crypto_falcon{512,1024}_*` | Original padded (`HASH_ID_ORIGINAL_FALCON`), pure-integer CT IEEE-754 (0 FPU / no `libm`), mandatory post-sign verify self-check. |
| `pallet-pq-keys` & `SubtensorSignature` | `bt_subtensor_pq_keys_*` | Spec `607` commitments (`KeyAlg` `0..=3`, `MlDsa44` protocol byte `5`), seed/scalar derivation, native/H160 binding payloads, migrated payloads (sign PQ payloads with context `BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT`), P-384 rolling/transition prehashes, and `SubtensorSignature` (`3..=8`) signed v4 extrinsic encoders. |
| Authorization profiles | `bt_subtensor_*` | All 8 rotating/fixed profiles (`hashed_v1`, `mldsa65`, `falcon512`, `falcon1024`), stateless fixed-account derivation (`bt_subtensor_{mldsa65,falcon512,falcon1024}_derive_fixed_account`), `tao_`/`bth2_` receiving addresses, `138 B` `BTHMSG01` envelopes, `HashedAccounts::EvmAliases` key/proof verification. |
| Supporting crypto | `bt_crypto_*` | SHA-384 (`bt_crypto_sha2_384_hash`), HKDF-SHA256/512, 24-word `bt_crypto_bip39_standard_seed`, `bt_crypto_ecdsa_{public_key_derive,sign,verify,account_id}`, 14-encoding `bt_crypto_ed25519_is_small_order_encoding`, `bt_crypto_curve25519_rejects_legacy_public_keys`, `bt_crypto_safe_{multi,derivative,pure}_account_id` (max 64 attempts / 100 signatories). |
| `btauth/1` | `bt_rpc_btauth_*` | Supports `ed25519`, `sr25519`, `hashed`, and `hashed-ed25519` (`138 B` `BTHMSG01`, `X-Bittensor-Crypto`); rejects PQ profiles. Applies Unicode 16.0.0 full uppercase to UTF-8 HTTP methods without CR/LF. |

## Light-client verification

All light-client exports are link-isolated from signing paths so classical
signing closures retain `0 B` of finality or ML-DSA-87 code when unused:

- **Block headers and digests:** `bt_runtime_header_decode`,
  `bt_runtime_header_hash`, `bt_runtime_header_digest_cursor_init`, and
  `bt_runtime_digest_cursor_next` (`BtRuntimeDigestCursor`, 40 B aligned to 8).
- **Ordered `extrinsics_root`:** `bt_runtime_extrinsics_root_compute` and
  `bt_runtime_extrinsics_root_verify` for `BT_RUNTIME_STATE_VERSION_V0` and
  `BT_RUNTIME_STATE_VERSION_V1` with zero scratch.
- **Child-trie and multi-key storage proofs:**
  `bt_metadata_child_storage_root_verify`,
  `bt_metadata_child_storage_proof_verify`,
  `bt_metadata_proof_index_workspace_len`,
  `bt_metadata_storage_proof_verify_many`, and
  `bt_metadata_child_storage_proof_verify_many` (writes `BtOptionalSlice`
  results atomically only after every key verifies).
- **Classical GRANDPA:** `bt_runtime_grandpa_workspace_{len,align}`,
  `bt_runtime_grandpa_justification_verify`, and
  `bt_runtime_grandpa_warp_proof_verify` (refuses unauthenticated
  `ForcedChange` digests).
- **Subtensor PQ GRANDPA:** `bt_subtensor_grandpa_scratch_{len,align}`
  (`9,216` B, align `4`), `bt_subtensor_grandpa_workspace_{len,align}`,
  `bt_subtensor_grandpa_justification_verify`, and
  `bt_subtensor_grandpa_warp_proof_verify` (`BT_SUBTENSOR_GRANDPA_CONTEXT`,
  canonical `PqAuthorityId` and pre-PQ `v498` legacy format, enforcing PQ
  anti-downgrade).

## Protocol details

- **Ed25519 verification:** Substrate ZIP-215 (`ed25519-zebra`) accept set —
  canonical `S`, decompressible points, cofactored equation.
- **SURI paths (`*_from_uri`):**
  `(mnemonic | 0x + 64 hex)? ("/" soft | "//" hard)* ("///" password)?`.
  Nonempty required; omitting the phrase before a path selects Substrate's dev
  phrase; ed25519 allows hard junctions only; sr25519 allows hard and soft.
  `*_derive_path` accepts junctions only (empty path = no-op, empty junction =
  error).
- **BIP-39 corpus:** English 2,048-word lookup returns static borrowed slices;
  prefix lookup returns a half-open range for lowercase ASCII.
- **Multisig derivation (`bt_crypto_multi_account_id_derive`):** requires
  strictly increasing unique signatories; encodes the `u16` threshold verbatim.
- **Timelock weights:** decoder tries current (32-byte hotkey prefix) then
  legacy (`NULL` hotkey), requiring full input consumption.
  `bt_timelock_decrypt` accepts `AES_GCM_` only and ignores trailing bytes
  after the outer envelope and after the nonce to match upstream.
- **EVM transactions:** canonical RLP, low-S signatures, EIP-155 legacy
  `v >= 37`, typed `0x01`/`0x02`/`0x04` (nonzero transaction chain ID), EIP-7702
  authorization lists capped at 1..=255 entries (wildcard chain ID `0` accepted)
  with opaque signature integers.
- **Frontier JSON-RPC:** binary inputs emit canonical `0x` hex;
  `eth_getTransactionCount`/`eth_call`/`eth_estimateGas` require an explicit
  `BtRpcBlockNumberOrHash` (no silent `"latest"` default).

## Threads

Metal has no mutable global state. Any number of threads may share an
initialized `const BtMetadata *` concurrently. Separate calls are thread-safe
whenever their writable buffers do not overlap and no thread mutates bytes
borrowed by another call.
