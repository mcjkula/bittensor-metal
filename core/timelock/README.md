# bittensor-timelock

Drand quicknet timelock IBE over BLS12-381 with AES-GCM for Bittensor commit-reveal weights in [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown` (`wasm32` builds are for public-input host operations, not constant-time secret-key custody; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32))

## Install

```toml
[dependencies]
bittensor-timelock = "0.2.2"
```

## Usage

```rust
use bittensor_timelock::quicknet;

let round = quicknet::round_at(1_700_000_000);
let timestamp = quicknet::round_time(round)?;
assert!(timestamp >= 1_700_000_000);
```

## Modules

- `quicknet` — drand quicknet network parameters, round arithmetic, and pulse verification
- `ibe` — identity-based encryption and decryption over BLS12-381
- `weights_tlock` — Subtensor timelocked weight payload encoding and encryption
- `bls12_381` — constant-time BLS12-381 field, curve, hash-to-curve, and pairing primitives
- `aes_gcm` — constant-time AES-GCM authenticated encryption

## Links

- [API documentation](https://docs.rs/bittensor-timelock)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
