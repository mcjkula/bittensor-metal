# bittensor-scale

Zero-allocation SCALE codec primitives for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal): fixed-width integers, canonical compact integers, byte strings, and UTF-8 sequences.

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations, zero external dependencies
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-scale = "0.2.2"
```

## Usage

```rust
use bittensor_scale::compact::{self, MAX_ENCODED_BYTES};

let mut wire = [0_u8; MAX_ENCODED_BYTES];
let len = compact::encode_into(1_000_000_000, &mut wire)?;
let (value, rest) = compact::decode::<u64>(&wire[..len])?;
assert_eq!(value, 1_000_000_000);
assert!(rest.is_empty());
```

## Modules

- `compact` — canonical SCALE compact integer sizing, encoding, and decoding (rejects non-minimal encodings)
- `primitive` — little-endian fixed-width integers, `bool`, and fixed byte arrays
- `sequence` — length-prefixed byte slices and UTF-8 text
- `output` — shared output-buffer error type (`EncodeError`)

## Links

- [API documentation](https://docs.rs/bittensor-scale)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Bittensor Metal](https://github.com/shukuzo/bittensor-metal)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
