# bittensor-weights

Shared Subtensor neuron UID (`Uid`) and weight (`Weight`) types used by [`bittensor-subtensor`](https://crates.io/crates/bittensor-subtensor) and [`bittensor-timelock`](https://crates.io/crates/bittensor-timelock).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations, zero external dependencies
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-weights = "0.2.2"
```

## Usage

```rust
use bittensor_weights::{Uid, Weight};

let uid = Uid::new(7);
let weight = Weight::new(u16::MAX);
assert_eq!((uid.get(), weight.get()), (7, 65_535));
```

## Links

- [API documentation](https://docs.rs/bittensor-weights)
- [Bittensor Metal](https://github.com/shukuzo/bittensor-metal)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
