# C interface

[`include/bittensor_metal.h`](../include/bittensor_metal.h) declares the base
C11/C++17 API (461 exports, 186 types, 81 status codes).

- Functions use `bittensor_metal_*`, types `BittensorMetal*`, macros
  `BITTENSOR_METAL_*`.
- Version macros: `BITTENSOR_METAL_VERSION_{MAJOR,MINOR,PATCH}` and
  `BITTENSOR_METAL_VERSION_STRING`.
- Library installation, CMake, and pkg-config live in
  [Getting started](GETTING_STARTED.md#installed-files).

## Memory, slices, and scratch

Metal never allocates. The caller supplies all input, output, scratch, cursor,
and metadata workspace buffers.

| Carrier | Meaning |
|---|---|
| `BittensorMetalSlice` | Borrowed read-only bytes (`ptr`, `len`). Not NUL-terminated. `NULL` is valid only when `len == 0`. |
| `BittensorMetalMutSlice` | Caller-owned writable bytes (`ptr`, `len`). |
| `BittensorMetalScratch` | Transient per-call workspace (`ptr`, `len`). Distinct type so it cannot be swapped with output. |
| Typed slices (`BittensorMetal<T>Slice` / `MutSlice`) | Pointer + element count for typed SCALE sequences. |
| Nominal byte structs | One-field structs (`AccountId32`, `H160`, `H256`, `U128`, `U256`, keys, signatures, `NetUid`, `Uid`, `Weight`) so mismatched types fail compilation. |
| Fixed byte arrays (`uint8_t[N]`) | Passed as pointers; `NULL` returns `INVALID_ARGUMENT`. |
| Opaque cursors | Fixed 8-byte-aligned storage; declare directly on the stack and pass by pointer. |

**Key rules:**

- **No aliasing:** writable outputs, scratch, and workspaces must not overlap
  each other or any input read/retained by the call (returns
  `BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES`).
- **Uninitialized buffers allowed:** outputs, scratch, and workspaces may start
  uninitialized (`MaybeUninit`-safe).
- **Failure atomicity:** a failing call leaves published outputs untouched
  except where documented to write a required byte count; scratch contents on
  failure are unspecified (secrets are still wiped).
- **Query scratch sizes at runtime:** every scratch-taking family provides
  `*_len(void)` and `*_align(void)`:

```c
const size_t scratch_len = bittensor_metal_shield_scratch_len();
const size_t scratch_align = bittensor_metal_shield_scratch_align();
```

- **Optionals:** inline optional fields carry a `present` / `*_present` flag
  accepting only `BITTENSOR_METAL_FALSE` or `BITTENSOR_METAL_TRUE`. For
  optional borrowed names (`field_name`, `variant_name`, `type_name`),
  `{NULL, 0}` means absent while `{non_null, 0}` means present and empty.
- **Wide integers:** SCALE integers up to 64 bits use native C integers; 128-
  and 256-bit integers use little-endian byte arrays (two's complement when
  signed).

## Status codes and two-pass sizing

Fallible functions return `BittensorMetalStatus` (`BITTENSOR_METAL_STATUS_OK`
on success).

- **One-shot encoders:** passing `{NULL, 0}` output returns
  `BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL` and writes the exact required size
  into `*out_written` (or `OK` with `0` for legitimately empty outputs). EVM
  signing returns a conservative upper bound for zero capacity without reading
  the private key; any nonzero capacity signs and reports the exact size.
- **Metadata / proof / signing constructors:** pass `{NULL, 0}` workspace (and
  optional `NULL` handle/scratch) to receive the exact workspace requirement
  with `BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE`, then re-call with an
  aligned workspace of that size.
- **Value encoder cursor:** initialize with `{NULL, 0}` output to measure, push
  all values, and finalize to get `required` (track the maximum reported across
  storage-key staging pushes), then reinitialize with that capacity:

```c
size_t required = 0;
uint32_t error_field = 0;
BittensorMetalValueEncoderCursor encoder;
BittensorMetalStatus status = bittensor_metal_metadata_value_encoder_cursor_call_init(
    metadata, &call, (BittensorMetalMutSlice){ NULL, 0 }, &encoder);
if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
}
/* Push call arguments, returning on any error. */
status = bittensor_metal_metadata_value_encode(&encoder, &required, &error_field);
```

- **Proof error groupings:** `METADATA_MALFORMED` (bad envelope/nodes/geometry),
  `METADATA_PROOF_INCOMPLETE` (missing type closure), `RUNTIME_METADATA_MISMATCH`
  (schema mismatch), `METADATA_HASH_MISMATCH` (digest mismatch),
  `METADATA_STORAGE_ABSENT` (valid trie non-inclusion proof—never returned on
  malformed proofs).

## Metadata, cursors, and typed encoding

- **`bittensor_metal_metadata_init`** borrows both the encoded V15/V16
  metadata bytes and the aligned workspace. Keep both pinned and unchanged for
  the handle's lifetime; copying the handle struct does not clone a valid
  handle.
- **Value cursors (`next`, `next_many`, `skip`)** stream SCALE values without
  allocating a tree. `node.encoded` covers only that node's header or leaf
  bytes. Accept a value only after `next` sets `has_value = false` or
  `next_many` sets `done = true` (a malformed suffix can fail after earlier
  nodes were yielded).
- **`BIT_SEQUENCE` nodes** publish `bit_sequence_format` (`store` = 8/16/32/64,
  `order` = `LSB0=0` / `MSB0=1`) alongside canonical little-endian packed bytes
  and exact bit count. See
  [`docs/examples/metadata_value_cursor_next.c`](examples/metadata_value_cursor_next.c).
- **Value encoder cursor** exposes the eight scale-info pushes
  (`composite_push`, `variant_push`, `sequence_push`, `array_push`,
  `tuple_push`, `primitive_push`, `compact_push`, `bit_sequence_push`) plus
  `bytes_push` (`[N]u8`) and `encoded_push` (validates and copies an already
  SCALE-encoded subtree).
- **Type-path cursors** yield borrowed scale-info path segments one at a time.

## Extrinsics and signatures

Signed extrinsic encoders are split by scheme:

```text
bittensor_metal_runtime_signed_extrinsic_ed25519_encode
bittensor_metal_runtime_signed_extrinsic_sr25519_encode
bittensor_metal_runtime_signed_extrinsic_ecdsa_encode
bittensor_metal_runtime_signed_extrinsic_raw_encode
```

- Classical functions encode `MultiAddress::Id` (v4, extension version 0) with
  Substrate's 256-byte BLAKE2b-256 payload shortening rule.
- `*_raw_encode` encodes `MultiAddress::Raw` carrying Release 499 authorization
  proofs (`106` B Hashed v1, `1,669` B Falcon-512, `3,179` B Falcon-1024, or
  `5,367` B ML-DSA-65) over streaming unshortened payloads up to 16 MiB.
  `bittensor_metal_runtime_raw_address_tag` resolves the `Raw` variant index
  from metadata.
- Bare encoding uses v4 when declared, else v5. Extrinsic decoding accepts Bare
  v4/v5 (`0x04`/`0x05`), Signed v4 (`0x84`, `Id` and `Raw`), and General v5
  (`0x45`, extension version 0).

## Retained Subtensor construction

Designed for offline/hardware signers: a host builds a compact RFC-0078 proof
(`bittensor_metal_metadata_proof_encode` or `bittensor_metal_shield_proof_encode`),
and the signer validates, reviews, and signs without ever holding full metadata.

| Step | Function | What it enforces |
|---|---|---|
| 1. Proof transaction | `bittensor_metal_metadata_proof_transaction_init` | Validates call, explicit/implicit extensions, and RFC-0078 proof; binds reconstructed metadata digest via `CheckMetadataHash`. |
| 2. Signing transaction | `bittensor_metal_subtensor_signing_transaction_init` | Takes signing ownership from the proof transaction. Requires canonical mode-1 `CheckMetadataHash` + `Some(digest)`, resolves `MultiAddress`/`MultiSignature`, validates mortal header + `System.LastRuntimeUpgrade` (or immortal `CheckGenesis`), and verifies optional Multisig/Proxy call preimages (all 9 `call_hash` calls including `*_safe`). |
| 3. MEV Shield (optional) | `bittensor_metal_shield_transaction_init` | Takes ownership of an inner `SigningTransaction`, authenticates outer extensions/header/`MevShield.NextKey`/`NextKeyExpiresAt`, enforces `32,768` B (`submit_encrypted`) / `8,192` B (`store_encrypted`) limits and `MAX_SHIELD_ERA_PERIOD = 8`, seals inner extrinsic into `MevShield.submit_encrypted`, and signs outer. Use `bounds_for` for exact profile sizing and `validate_successor_authority` for same-account rotation checks. |
| 4. Versioned order | `bittensor_metal_subtensor_versioned_order_init` | Binds a `MetadataProofValue` to `VersionedOrder::V1`/`V2` (rejects netuid 0 with `SUBTENSOR_INVALID_NETUID`), signs raw/wrapped/readable form. `VersionedOrder::Authorized` is never detached-signed; use `*_authorized_order_id` and `*_authorized_approval_commitment`. |

**Ownership & consumption:**

- Retained cursors (`CallPreimage`, `VersionedOrder`, `Shield`) are copyable
  and validate owner state on every step.
- Terminal encoding verifies the signature before writing and consumes the
  handle chain; all copies thereafter return `BITTENSOR_METAL_STATUS_CONSUMED`.
  Failure preserves ownership and outputs.
- Terminal outputs may overlap consumed request inputs (e.g. proof or order
  bytes), never retained workspace or signature inputs.
- Release 499 profile terminal encoders (`hashed_sr25519`, `hashed_ed25519`,
  `mldsa65`, `falcon512`, `falcon1024`) are separate symbols so classical links
  retain 0 B of post-quantum code. Query their output size with
  `bittensor_metal_subtensor_signing_transaction_profile_extrinsic_len`.

See [Safety](SAFETY.md#trust-boundary) for what these proofs guarantee and what
remains application policy.

## Post-quantum crypto and authorization

| Family | Exports | Notes |
|---|---|---|
| ML-DSA-65 (FIPS 204) | `bittensor_metal_crypto_mldsa65_*` | Caller scratch (`_len`/`_align`), consensus bounded rejection sampling (`<= 894` B `RejNTTPoly`, `<= 221` B `SampleInBall`), `verify_mu`. |
| Falcon-512 / 1024 | `bittensor_metal_crypto_falcon{512,1024}_*` | Original padded (`HASH_ID_ORIGINAL_FALCON`), pure-integer CT IEEE-754 (0 FPU / no `libm`), mandatory post-sign verify self-check. |
| Authorization profiles | `bittensor_metal_subtensor_*` | All 8 rotating/fixed profiles (`hashed_v1`, `mldsa65`, `falcon512`, `falcon1024`), `tao_`/`bth2_` receiving addresses, `138 B` `BTHMSG01` envelopes, `HashedAccounts::EvmAliases` key/proof verification. |
| Supporting crypto | `bittensor_metal_crypto_*` | HKDF-SHA256/512, 24-word `bip39_standard_seed`, `ecdsa_account_id`, 14-encoding `ed25519_is_small_order_encoding`, `curve25519_rejects_legacy_public_keys`, `safe_{multi,derivative,pure}_account_id` (max 64 attempts / 100 signatories). |
| `btauth/1` | `bittensor_metal_rpc_btauth_*` | Supports `ed25519`, `sr25519`, `hashed`, and `hashed-ed25519` (`138 B` `BTHMSG01`, `X-Bittensor-Crypto`); rejects PQ profiles. Applies Unicode 16.0.0 full uppercase to UTF-8 HTTP methods without CR/LF. |

## Protocol details

- **Ed25519 verification** follows Substrate's ZIP-215 (`ed25519-zebra`) accept
  set: canonical `S`, decompressible points, cofactored equation.
- **SURI paths** (`*_from_uri`):
  `(mnemonic | 0x + 64 hex)? ("/" soft | "//" hard)* ("///" password)?`.
  Nonempty required; omitting the phrase before a path selects Substrate's dev
  phrase; ed25519 allows hard junctions only; sr25519 allows hard and soft.
  `*_derive_path` accepts junctions only (empty path = no-op, empty junction =
  error).
- **BIP-39 corpus:** English 2,048-word lookup returns static borrowed slices;
  prefix lookup returns a half-open range for lowercase ASCII.
- **Multisig derivation** (`multi_account_id_derive`): requires strictly
  increasing unique signatories; encodes the `u16` threshold verbatim.
- **Timelock weights:** decoder tries current (32-byte hotkey prefix) then
  legacy (NULL hotkey), requiring full input consumption. `timelock_decrypt`
  accepts `AES_GCM_` only and matches upstream by ignoring trailing bytes after
  the outer envelope and after the nonce.
- **EVM transactions:** canonical RLP, low-S signatures, EIP-155 legacy
  `v >= 37`, typed `0x01`/`0x02`/`0x04` (nonzero transaction chain ID), EIP-7702
  authorization lists capped at 1..=255 entries (wildcard chain ID `0` accepted)
  with opaque signature integers.
- **Frontier JSON-RPC:** binary inputs emitted as canonical `0x` hex;
  `eth_getTransactionCount`/`eth_call`/`eth_estimateGas` require explicit
  `BittensorMetalRpcBlockNumberOrHash` (no silent `"latest"` default).

## Threads

Metal has no mutable global state. Any number of threads may share an
initialized `const BittensorMetalMetadata *` concurrently. Separate calls are
thread-safe whenever their writable buffers do not overlap and no thread
mutates bytes borrowed by another call.
