# bittensor-timing

Constant-time selection, comparison, bounded stack wiping, and optimizer barriers for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, zero heap allocations, zero external dependencies
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-timing = "0.2.2"
```

## Usage

```rust
use bittensor_timing::{Choice, DataIndependentTiming, eql, select};

let _guard = DataIndependentTiming::enable();

let a = [0x11_u8; 4];
let b = [0x22_u8; 4];
let chosen = select(a, b, Choice::from_low_bit(1));
assert!(eql(&chosen, &a));
```

## Platform notes

- **AArch64 (`+dit,+sb`):** `DataIndependentTiming` sets hardware `DIT` and emits `SB`, restoring prior state on drop.
- **Other native targets:** uses an empty inline-assembly compiler barrier and register barrier (`opaque`, `opaque_u32`, `opaque_u64`).
- **WebAssembly (`wasm32-unknown-unknown`):** uses volatile portable barriers and `compiler_fence(Ordering::SeqCst)` without inline assembly or hardware `DIT`/`SB`. WebAssembly runtimes and JITs do not provide constant-time execution or stack-wipe guarantees; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32).

## Links

- [API documentation](https://docs.rs/bittensor-timing)
- [Bittensor Metal](https://github.com/shukuzo/bittensor-metal)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
