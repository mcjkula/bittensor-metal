# bittensor-subtensor

Subtensor protocol primitives for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal): weights, `SigningTransaction`, `pallet-pq-keys`, `SubtensorSignature`, post-quantum GRANDPA finality verification, authorization profiles, call preimages, versioned orders, and EVM aliases.

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown` (`wasm32` builds are for public-input host work such as decoding, proof generation, transaction assembly, and verification, not constant-time secret-key custody; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32))

## Install

```toml
[dependencies]
bittensor-subtensor = "0.2.2"
```

## Usage

```rust
use bittensor_subtensor::weights::{self, NetUid};

let storage_index = weights::mechanism_storage_index(NetUid::new(1), 0)?;
assert_eq!(storage_index.get(), 1);
```

## Modules

- `pq_keys` — Subtensor `v607` `pallet-pq-keys` commitments, bindings, streaming sign/verify (`ML-DSA-65`, `ML-DSA-44`, `SLH-DSA-SHAKE-128s`, `P-384`), and `SubtensorSignature` (`0..=8`) framing
- `grandpa` — `subtensor_pq_consensus` post-quantum (`ML-DSA-44/65/87`, `SLH-DSA-SHAKE-128s`) and legacy `v498` GRANDPA justification and warp-sync verification with PQ anti-downgrade enforcement
- `signing_transaction` — RFC-0078 proof-backed transaction binding, call review, and signing
- `authorization` — classical, hashed, Falcon, and ML-DSA authorization profiles
- `weights` — subnet mechanism indices, commit-reveal hashes, and weight clipping/quantization
- `call_preimage`, `versioned_order`, `evm_aliases`, `storage_value` — Subtensor call preimages, `V1`/`V2`/`Authorized` orders, and storage decoders

## Links

- [API documentation](https://docs.rs/bittensor-subtensor)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
