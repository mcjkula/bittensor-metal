# Getting started

Use Bittensor Metal directly from `no_std` Rust crates, or build and link the
native C11/C++17 libraries.

## Requirements

- **Building from source or using Rust crates:** Rust 1.100.0 (`rust-toolchain.toml`).
- **Linking prebuilt C libraries:** a C11 or C++17 compiler. CMake and
  pkg-config are optional; Rust is not required.
- **AArch64 builds:** `bittensor-timing` selects hardware `DIT` and `SB` at
  compile time when both target features `+dit` and `+sb` are enabled (the
  default on Apple Silicon) and selects the portable compiler timing barrier on
  targets compiled without them (such as stock Linux arm64, Graviton2, or
  Raspberry Pi 4/5). A binary compiled with `+dit,+sb` executes those
  instructions unconditionally. To opt in on Linux arm64 CPUs with `FEAT_DIT`,
  export:

```sh
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C target-feature=+dit,+sb'
```

## Use from Rust

### Core crates

Depend on any subset of the ten `#![no_std]`, `#![forbid(unsafe_code)]` core
crates (`bittensor-scale`, `bittensor-crypto`, `bittensor-timelock`,
`bittensor-shield`, `bittensor-metadata`, `bittensor-runtime`,
`bittensor-subtensor`, `bittensor-evm`, `bittensor-rpc`, `bittensor-weights`):

```toml
[dependencies]
bittensor-crypto = { path = "../bittensor-metal/core/crypto" }
bittensor-runtime = { path = "../bittensor-metal/core/runtime" }
bittensor-subtensor = { path = "../bittensor-metal/core/subtensor" }
```

Every error enum implements `Display` and `core::error::Error` (with `source()`
and `From`), public scratch types provide `const EMPTY` / `const ZERO`
initializers, and every secret or secret-holding scratch type implements
`Zeroize`, `Drop`, and `ZeroizeOnDrop` (public-input verification scratches
implement `Zeroize`). `bittensor-runtime` exposes its modules directly at the
crate root (`era`, `cursor`, `encoding`, `extensions`, `extrinsic`, `message`,
`sign`, `signed`).

### Standalone generated runtime crate

For typed Subtensor calls, storage keys, events, errors, runtime APIs, view
functions, and direct extrinsic signing with zero `Metadata` workspace, generate
the standalone `bittensor-node-subtensor` crate from a pinned Metadata V16 file:

```sh
cargo run --locked --release -p bittensor-runtime-compile -- \
  --rust-only --metal-path ../core \
  metadata/subtensor.scale ./subtensor-rt
```

(Pass `--metal-git <url> --metal-rev <rev>` instead of `--metal-path` to pin
the core crates to a Git commit.) Add the generated `interface/` package to
`Cargo.toml`:

```toml
[dependencies]
bittensor-node-subtensor = { path = "./subtensor-rt/interface" }
```

```rust
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::calls::RuntimeCall;
use bittensor_node_subtensor::extensions::TransactionExtensions;
use bittensor_node_subtensor::extrinsic;
use bittensor_node_subtensor::types::{AccountId32, Era, H256, Mode, NetUid, TaoBalance};

let call = AddStake {
    hotkey: AccountId32(hotkey_bytes),
    netuid: NetUid::new(1),
    amount_staked: TaoBalance(1_000_000_000),
};

let extensions = TransactionExtensions {
    check_genesis: H256(genesis_hash),
    check_mortality: Era::Immortal,
    check_mortality_implicit: H256(genesis_hash),
    check_nonce: nonce,
    charge_transaction_payment: TaoBalance(0),
    check_metadata_hash_mode: Mode::Disabled,
    check_metadata_hash: None,
};

let mut wire = [0_u8; 256];
let len = extrinsic::sign_sr25519(
    &extensions,
    &RuntimeCall::from(call),
    &keypair,
    &entropy,
    &mut wire,
)?;
```

See [Runtime generation](RUNTIME.md) for all compiler options and generated
modules.

## Build and install C libraries

Build and install the base header, host libraries, Cortex-M33 archives, and
CMake/pkg-config files into `dist/`:

```sh
tools/verify.sh release-artifacts --prefix dist
```

Pass `--host-only` to build only the host libraries without Arm cross-targets:

```sh
tools/verify.sh release-artifacts --host-only --prefix dist
```

To build offline from an extracted source archive (`tools/verify.sh source-package`,
which vendors `zeroize` under `vendor/`):

```sh
cargo build --offline --locked \
  --config 'source.crates-io.replace-with="vendored"' \
  --config 'source.vendored.directory="vendor"'
```

### Installed files

The prefix receives `include/bittensor.h`,
`share/licenses/bittensor-metal/LICENSE`, host libraries plus CMake/pkg-config
metadata under `lib/`, and (unless `--host-only` is passed) Cortex-M33 archives
under `lib-cortex-m33-soft-float/` and `lib-cortex-m33-hard-float/`.

| Target | Static library | Shared library |
|---|---|---|
| Linux x86-64 | `libbittensor_metal.a` | `libbittensor_metal.so.<version>` (`SONAME` `libbittensor_metal.so.0`, symbol version `BT_0`) |
| macOS arm64 | `libbittensor_metal.a` | `libbittensor_metal.<version>.dylib` (`@rpath/libbittensor_metal.0.dylib`) |
| Windows x86-64 | `bittensor_metal_static.lib` | Static only |

Static and shared libraries export the exact same C symbols.

## Link from C

### pkg-config

```sh
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -std=c11 docs/examples/metadata_call_encode.c \
  tests/conformance/metadata_call_encode_main.c \
  -o metadata-call-encode \
  $(pkg-config --cflags --libs bittensor-metal)

./metadata-call-encode metadata/subtensor.scale
```

`bittensor-metal.pc` sets the shared-library rpath (`-Wl,-rpath,${libdir}`), so
linked binaries run directly without `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`.

### CMake

```cmake
cmake_minimum_required(VERSION 3.16)
project(example C)

find_package(BittensorMetal 0.2 REQUIRED)

add_executable(example main.c)
target_link_libraries(example PRIVATE BittensorMetal::metal)
```

```sh
cmake -S . -B build -DCMAKE_PREFIX_PATH="$PWD/dist"
cmake --build build
```

- `BittensorMetal::metal` selects static unless `BUILD_SHARED_LIBS` is on.
- `BittensorMetal::metal_static` / `BittensorMetal::metal_shared` select
  explicitly (Windows provides `metal_static` only).
- `BittensorMetal::metal_static` defines `BT_STATIC` automatically.
- `BittensorMetal_TARGET` carries the selected target triple.

### Direct linking

Define `BT_STATIC` when linking a static archive directly (on Windows, static
linkage is the default; define `BT_DLL` only when importing a Windows DLL):

```sh
cc -std=c11 -DBT_STATIC -Idist/include \
  docs/examples/metadata_call_encode.c \
  tests/conformance/metadata_call_encode_main.c \
  dist/lib/libbittensor_metal.a \
  -o metadata-call-encode
```

## Cross-compilation and Cortex-M33

Build `bittensor-link-root` as a `staticlib` for any supported target:

```sh
rustup target add --toolchain 1.100.0 x86_64-unknown-linux-musl
cargo rustc --locked --release -p bittensor-link-root \
  --target x86_64-unknown-linux-musl --crate-type staticlib
```

For Cortex-M33, `tools/verify.sh release-artifacts` installs both
`lib-cortex-m33-soft-float` (`thumbv8m.main-none-eabi`) and
`lib-cortex-m33-hard-float` (`thumbv8m.main-none-eabihf`) with their own CMake
and pkg-config files. Point `BittensorMetal_DIR` or `PKG_CONFIG_PATH` at the
matching subdirectory, for example:

```sh
-DBittensorMetal_DIR="$PWD/dist/lib-cortex-m33-soft-float/cmake/BittensorMetal"
```

Installed ELF archives localize `compiler_builtins` memory helpers so they do
not collide with firmware libc; arithmetic helpers such as `__aeabi_uldivmod`
resolve internally. Firmware links must supply:

```text
__aeabi_memclr  __aeabi_memclr4  __aeabi_memclr8
__aeabi_memcpy  __aeabi_memcpy4  __aeabi_memcpy8
__aeabi_memmove __aeabi_memset   __aeabi_memset4
memcmp
```

Verify cross-target builds, link-time panic elimination, and Cortex-M33 QEMU
execution:

```sh
tools/verify.sh freestanding-matrix
tools/verify.sh freestanding-link
tools/verify.sh c-consumer-qemu
```

## Generated Subtensor interface

Install the pinned generated Subtensor headers, libraries, and CMake/pkg-config
files (`BittensorSubtensor::subtensor`, `bittensor-subtensor.pc`):

```sh
tools/verify.sh runtime-artifacts --host-only --prefix dist
```

Or generate typed C and Rust packages from any Metadata V16 file:

```sh
cargo run --locked --release -p bittensor-runtime-compile -- \
  --metal-path ../../../core \
  metadata/subtensor.scale dist/runtime/subtensor
```

See [Runtime generation](RUNTIME.md) for linking and upgrading generated
interfaces, and [C interface](C_API.md) for the base ABI contract.
