<p align="center">
  <img src="docs/media/bittensor-metal.png" width="400" alt="Bittensor" />
</p>

<h1 align="center">Bittensor Metal</h1>

<p align="center">
  Zero-allocation C/C++ and Rust library for Bittensor.
</p>

---

Bittensor Metal ships as a C11/C++17 library and as `no_std` Rust crates.
Written in Rust, it covers the Subtensor wire format, Metadata V15/V16,
RFC-0078 proofs, and classical/post-quantum cryptography with **one** external
dependency (`zeroize`), **zero** heap allocations, **zero** `unsafe` in protocol
crates, and **zero** surviving panic paths at link time.

It compiles for Linux, macOS, Windows, big-endian `s390x`, RISC-V, and
Cortex-M33 microcontrollers (e.g. Raspberry Pi Pico 2 / RP2350), where a full
classical signing closure links in **137 KB** (`75 KB` for key derivation alone,
`214 KB` for the complete classical union, with `0 B` of ML-DSA-65 or Falcon
code retained when unused).

## At a glance

Encode `SubtensorModule::add_stake` directly into a stack buffer with static
dispatch and no runtime metadata resolver:

**C11**

```c
#include "bittensor_metal_node_subtensor.h"
#include <string.h>

BittensorMetalNodeSubtensorSubtensorModuleAddStakeArguments args = {0};
memcpy(args.hotkey.value, hotkey_bytes, sizeof args.hotkey.value);
args.netuid.value = 1u;
args.amount_staked.value = UINT64_C(1000000000);

uint8_t wire[BITTENSOR_METAL_NODE_SUBTENSOR_SUBTENSOR_MODULE_ADD_STAKE_ENCODED_BYTES];
BittensorMetalStatus status =
    bittensor_metal_node_subtensor_call_subtensor_module_add_stake_encode(&args, wire);
```

**Rust**

```rust
use runtime_interface::calls::subtensor_module::add_stake;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

let call = add_stake::Arguments {
    hotkey: AccountId32 { value: hotkey_bytes },
    netuid: NetUid { value: 1 },
    amount_staked: TaoBalance { value: 1_000_000_000 },
};

let mut wire = [0_u8; add_stake::Arguments::ENCODED_BYTES];
call.encode_into(&mut wire)?;
```

See [`docs/examples/`](docs/examples) for complete compiled examples, including
dynamic Metadata V16 call encoding and value-cursor traversal.

## Architecture

Ten `no_std`, `#![forbid(unsafe_code)]` crates form the protocol core. Every
output buffer, scratch buffer, workspace, and cursor is caller-owned.

| Crate | Scope |
|---|---|
| [`scale`](core/scale) | SCALE compact integers, primitives, byte strings, and text |
| [`crypto`](core/crypto) | Substrate hashes, HKDF, BIP-39, SURI, ed25519, sr25519, secp256k1/ECDSA, ML-DSA-65, Falcon-512/1024, and derived accounts |
| [`timelock`](core/timelock) | drand IBE (BLS12-381) and Subtensor timelocked weights |
| [`shield`](core/shield) | MEV Shield ML-KEM-768 and XChaCha20-Poly1305 encryption and transaction binding |
| [`metadata`](core/metadata) | Metadata V15/V16 decoding, cursors, typed encoding, RFC-0078 proofs, and storage proofs |
| [`runtime`](core/runtime) | Substrate extrinsic encoding/decoding, signing payloads, and eras |
| [`subtensor`](core/subtensor) | Weights, signing transactions, authorization profiles, receiving addresses, call preimages, versioned orders, and EVM aliases |
| [`evm`](core/evm) | H160 conversion, account association, and Legacy / EIP-2930 / 1559 / 7702 transactions |
| [`rpc`](core/rpc) | JSON-RPC framing and `btauth/1` request signing |
| [`weight_types`](core/weight_types) | Shared `Uid` and `WeightValue` carriers |

- **C ABI**: [`include/bittensor_metal.h`](include/bittensor_metal.h) + [`core/c`](core/c) + [`core/link_root`](core/link_root)
- **Runtime compiler**: [`tools/runtime/compiler`](tools/runtime/compiler) turns any validated Metadata V16 file into a typed C header and zero-copy Rust packages (`interface/`, `c/`, `link_root/`)

## Build

Requires Rust 1.100.0 (`rust-toolchain.toml`).

```sh
# Build and install static/shared libraries, header, and CMake/pkg-config files
tools/verify.sh release-artifacts --prefix dist

# Compile and run the C11 and C++17 examples
tools/verify.sh docs-examples

# Generate typed Rust and C interfaces from a Metadata V16 file
cargo run --locked --release -p runtime_compile -- metadata/subtensor.scale dist/runtime/subtensor
```

## Targets

| Target | Output |
|---|---|
| Linux x86-64 | Static and shared libraries |
| macOS arm64 | Static and shared libraries |
| Windows x86-64 | Static library (`bittensor_metal_static.lib`) |
| Cortex-M33 | Freestanding static libraries (soft-float and hard-float) |
| Linux s390x | Big-endian static library |
| RISC-V 32/64 | Freestanding static libraries (`riscv32imac`, `riscv64gc`) |

## Documentation

- [Getting started](docs/GETTING_STARTED.md) — installation, CMake, pkg-config, cross-compilation
- [C interface](docs/C_API.md) — ABI conventions, buffer ownership, error codes
- [Runtime generation](docs/RUNTIME.md) — Metadata V16 compiler and generated interfaces
- [Performance](docs/PERFORMANCE.md) — host benchmarks and Cortex-M33 footprints
- [Safety](docs/SAFETY.md) — memory model, constant-time discipline, trust boundaries
- [Security](docs/SECURITY.md) — vulnerability reporting
- [Contributing](docs/CONTRIBUTING.md) — workspace layout and local verification

## License

MIT. See [LICENSE](LICENSE).
