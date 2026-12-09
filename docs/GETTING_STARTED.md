# Getting started

Build the native libraries from source and link them from C or C++.

## Requirements

- **Building from source:** Rust 1.100.0 (`rust-toolchain.toml`).
- **Linking prebuilt C libraries:** a C11 or C++17 compiler. CMake and
  pkg-config are optional; Rust is not required.
- **AArch64 builds:** require CPU features `dit` and `sb` (`core/timing`
  enforces both at compile time). Apple Silicon includes both by default; on
  other AArch64 targets pass:

```sh
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C target-feature=+dit,+sb'
```

## Build and install

Build and install the base header, libraries, and CMake/pkg-config files into
`dist/`:

```sh
tools/verify.sh release-artifacts --prefix dist
```

To build offline from an extracted source archive (`tools/verify.sh source-package`,
which vendors `zeroize` under `vendor/`):

```sh
cargo build --offline --locked \
  --config 'source.crates-io.replace-with="vendored"' \
  --config 'source.vendored.directory="vendor"'
```

### Installed files

The prefix receives `include/bittensor_metal.h`, `share/licenses/bittensor-metal/LICENSE`,
host libraries plus CMake/pkg-config metadata under `lib/`, and Cortex-M33
archives under `lib-cortex-m33-soft-float/` and `lib-cortex-m33-hard-float/`.

| Target | Static library | Shared library |
|---|---|---|
| Linux x86-64 | `libbittensor_metal.a` | `libbittensor_metal.so.<version>` (`SONAME` `libbittensor_metal.so.0`, version `BITTENSOR_METAL_0`) |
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

LD_LIBRARY_PATH="$PWD/dist/lib" DYLD_LIBRARY_PATH="$PWD/dist/lib" \
  ./metadata-call-encode metadata/subtensor.scale
```

### CMake

```cmake
cmake_minimum_required(VERSION 3.16)
project(example C)

find_package(BittensorMetal 0.1 REQUIRED)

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
- The static target defines `BITTENSOR_METAL_STATIC` automatically.
- `BittensorMetal_TARGET` carries the selected target triple.

### Direct linking

Define `BITTENSOR_METAL_STATIC` when linking a static archive directly:

```sh
cc -std=c11 -DBITTENSOR_METAL_STATIC -Idist/include \
  docs/examples/metadata_call_encode.c \
  tests/conformance/metadata_call_encode_main.c \
  dist/lib/libbittensor_metal.a \
  -o metadata-call-encode
```

## Cross-compilation and Cortex-M33

Build `link_root` as a `staticlib` for any supported target:

```sh
rustup target add --toolchain 1.100.0 x86_64-unknown-linux-musl
cargo rustc --locked --release -p link_root \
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

Generate typed C and Rust packages for a pinned Metadata V16 runtime:

```sh
cargo run --locked --release -p runtime_compile -- metadata/subtensor.scale dist/runtime/subtensor
```

See [Runtime generation](RUNTIME.md) for linking and upgrading generated
interfaces, and [C interface](C_API.md) for the base ABI contract.
