# Getting started

Use Bittensor Metal directly from `no_std` Rust crates, or link the native
C11/C++17 libraries.

## Requirements

- **Building from source or using Rust crates:** Rust 1.100.0 (`rust-toolchain.toml`).
- **Linking prebuilt C archives:** a C11 or C++17 compiler (CMake and
  pkg-config optional; Rust is not required).
- **AArch64 timing features:** Apple Silicon enables hardware `DIT` and `SB` by
  default; stock Linux arm64 uses the portable compiler timing barrier unless
  compiled with `-C target-feature=+dit,+sb`. See
  [Safety](SAFETY.md#aarch64-dit-and-sb) before enabling hardware flags on
  Linux arm64.

## Use from Rust

Depend on any subset of the ten core crates directly from Git:

```toml
[dependencies]
bittensor-crypto = { git = "https://github.com/shukuzo/bittensor-metal", tag = "v0.2.0" }
bittensor-runtime = { git = "https://github.com/shukuzo/bittensor-metal", tag = "v0.2.0" }
bittensor-subtensor = { git = "https://github.com/shukuzo/bittensor-metal", tag = "v0.2.0" }
```

For a local checkout, replace `git` / `tag` with `path = "../bittensor-metal/core/<crate>"`.

To use statically typed Subtensor calls, storage keys, events, and extrinsic
signers without a runtime `Metadata` workspace, generate the standalone
`bittensor-node-subtensor` crate with `bittensor-runtime-compile`; see
[Runtime generation](RUNTIME.md) and [Rust interface](RUST_API.md).

## Install C/C++ libraries

### Prebuilt release archive

Download the archive for your target from the GitHub Release, verify its
checksum against `SHA256SUMS`, and extract it to a prefix (for example
`dist/`). No Rust toolchain is required.

### Build from source

Build and install the base header, host libraries, Cortex-M33 archives, and
CMake/pkg-config metadata into `dist/`:

```sh
tools/verify.sh release-artifacts --prefix dist
```

Pass `--host-only` to skip the Cortex-M33 cross-builds:

```sh
tools/verify.sh release-artifacts --host-only --prefix dist
```

To build offline from an extracted vendored source archive
(`tools/verify.sh source-package`, which vendors `zeroize` under `vendor/`):

```sh
cargo build --offline --locked \
  --config 'source.crates-io.replace-with="vendored"' \
  --config 'source.vendored.directory="vendor"'
```

### Installed layout

The prefix contains `include/bittensor.h`,
`share/licenses/bittensor-metal/LICENSE`, host libraries plus CMake/pkg-config
files under `lib/`, and (unless `--host-only` was passed) Cortex-M33 archives
under `lib-cortex-m33-soft-float/` and `lib-cortex-m33-hard-float/`.

| Target | Static library | Shared library |
|---|---|---|
| Linux x86-64 / arm64 | `libbittensor_metal.a` | `libbittensor_metal.so.<version>` (`SONAME` `libbittensor_metal.so.0`, symbol version `BT_0`) |
| macOS arm64 | `libbittensor_metal.a` | `libbittensor_metal.<version>.dylib` (`@rpath/libbittensor_metal.0.dylib`) |
| Windows x86-64 | `bittensor_metal_static.lib` | Static only |

Static and shared libraries export the exact same 506 C symbols.

## Link from C/C++

Save a minimal program as `main.c`:

```c
#include "bittensor.h"
#include <stdio.h>

int main(void) {
  BtSr25519MiniSecret seed = {{0x42}};
  BtSr25519Keypair keypair;
  BtSr25519PublicKey pubkey;
  if (bt_crypto_sr25519_keypair_from_mini_secret(&seed, &keypair) != BT_STATUS_OK ||
      bt_crypto_sr25519_public_key(&keypair, &pubkey) != BT_STATUS_OK) {
    return 1;
  }
  uint8_t ss58[BT_CRYPTO_SS58_MAX_BYTES];
  size_t len = 0u;
  BtAccountId32 account;
  for (size_t i = 0u; i < sizeof account.bytes; ++i) account.bytes[i] = pubkey.bytes[i];
  if (bt_crypto_ss58_encode(&account, 42u, BT_MUT_ARRAY(ss58), &len) != BT_STATUS_OK) {
    return 1;
  }
  printf("Bittensor Metal %s: %.*s\n", bt_version(), (int)len, (const char *)ss58);
  return bt_crypto_zeroize(BT_MUT_SLICE((uint8_t *)&keypair, sizeof keypair)) == BT_STATUS_OK ? 0 : 1;
}
```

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
./build/example
```

- `BittensorMetal::metal` picks static unless `BUILD_SHARED_LIBS` is enabled.
- `BittensorMetal::metal_static` / `BittensorMetal::metal_shared` pick
  explicitly (Windows provides `metal_static` only).
- `BittensorMetal::metal_static` defines `BT_STATIC` automatically.
- `BittensorMetal_TARGET` carries the installed target triple.

### pkg-config

```sh
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -std=c11 main.c -o example $(pkg-config --cflags --libs bittensor-metal)
./example
```

`bittensor-metal.pc` embeds `-Wl,-rpath,${libdir}` on Linux and macOS, so
shared-linked binaries run without `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`.
Pass `--static` to `pkg-config` for static linkage (`-DBT_STATIC`).

### Direct linking

Define `BT_STATIC` when linking a static archive directly (on Windows, static
linkage is the default; define `BT_DLL` only when importing a DLL):

```sh
cc -std=c11 -DBT_STATIC -Idist/include main.c dist/lib/libbittensor_metal.a -o example
./example
```

## Cross-compilation and Cortex-M33

Build `bittensor-link-root` as a `staticlib` for any supported Rust target:

```sh
rustup target add --toolchain 1.100.0 x86_64-unknown-linux-musl
cargo rustc --locked --release -p bittensor-link-root \
  --target x86_64-unknown-linux-musl --crate-type staticlib
```

For Cortex-M33, `release-artifacts` installs `lib-cortex-m33-soft-float`
(`thumbv8m.main-none-eabi`) and `lib-cortex-m33-hard-float`
(`thumbv8m.main-none-eabihf`), each with its own CMake and pkg-config files.
Point `BittensorMetal_DIR` or `PKG_CONFIG_PATH` at the matching ABI directory:

```sh
-DBittensorMetal_DIR="$PWD/dist/lib-cortex-m33-soft-float/cmake/BittensorMetal"
```

Installed ELF archives localize `compiler_builtins` memory helpers so they
never collide with firmware libc; arithmetic helpers such as `__aeabi_uldivmod`
resolve internally. Firmware links must supply:

```text
__aeabi_memclr   __aeabi_memclr4   __aeabi_memclr8
__aeabi_memcpy   __aeabi_memcpy4   __aeabi_memcpy8
__aeabi_memmove  __aeabi_memmove4  __aeabi_memmove8
__aeabi_memset   __aeabi_memset4   __aeabi_memset8
memcmp
```

Link with `-Wl,--gc-sections` so unused schemes are stripped cleanly (all seven
classical signing closures retain `0 B` of post-quantum or P-384 code).

## Next steps

- [C interface](C_API.md) — slices, scratch sizing, error codes, cursors, and crypto families
- [Rust interface](RUST_API.md) — `no_std` crate examples and module map
- [Runtime generation](RUNTIME.md) — generating typed Subtensor C and Rust packages
