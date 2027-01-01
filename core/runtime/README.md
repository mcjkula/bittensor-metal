# bittensor-runtime

Runtime-independent Substrate extrinsic construction, decoding, signing payloads, mortality eras, block headers, `extrinsics_root`, and classical GRANDPA finality verification for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-runtime = "0.2.2"
```

## Usage

```rust
use bittensor_runtime::era::{Era, MortalEra};

let era = Era::Mortal(MortalEra::new(64, 1_000));
let (wire, len) = era.to_wire();
assert_eq!(len, 2);

let birth = era.birth(1_000)?;
assert_eq!(birth.period, 64);
```

## Modules

- `era` — Substrate `Era` and `MortalEra` wire encoding and birth-block calculation
- `extensions` — transaction extension encoding and Metadata V15/V16 binding
- `message` — signing payload assembly and BLAKE2b-256 shortening
- `sign`, `signed` — signed extrinsic encoding and in-place framing
- `extrinsic`, `cursor`, `encoding` — v4/v5 extrinsic decoding and cursor traversal
- `header` — canonical Substrate block header decoding, BLAKE2b-256 hashing, and digest iteration
- `extrinsics_root` — zero-allocation ordered Patricia trie root computation and verification (`V0` and `V1`)
- `grandpa` — classical Ed25519 GRANDPA justification and checkpoint warp-sync proof verification

## Links

- [API documentation](https://docs.rs/bittensor-runtime)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
