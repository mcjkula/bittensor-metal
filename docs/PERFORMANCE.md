# Performance

All measurements use Rust 1.100.0 `--release --locked` (`opt-level = 3`,
`lto = "fat"`, `codegen-units = 1`, `overflow-checks = true`, `panic = "abort"`).

## Cortex-M33 linked footprint (`v0.2.0`)

Measured with GNU Arm 15.3.1 on `thumbv8m.main-none-eabihf` (`-C target-cpu=cortex-m33`,
`-Wl,--gc-sections`). Totals for classical closures report allocated section
bytes (`.text`, `.rodata`, and 8 B `.ARM.exidx`); caller buffers and stack are
separate.

### Classical signing closures

Post-quantum and P-384 code is link-isolated—all seven classical closures
retain **0 B** of ML-DSA-44, ML-DSA-65, SLH-DSA-SHAKE-128s, P-384, Falcon, or
`pallet-pq-keys` code or tables.

| Profile | `.text` | `.rodata` | Total |
|---|---:|---:|---:|
| Keys (`keys`, 8 roots) | 48,722 B | 29,416 B | **78,146 B** |
| ProofValue / RAW orders (`order_raw`, 24 roots) | 117,390 B | 20,371 B | **137,769 B** |
| Ordinary signing + traversal (`ordinary`, 27 roots) | 133,994 B | 20,642 B | **154,644 B** |
| Signing + call preimages (`preimage`, 34 roots) | 136,026 B | 20,666 B | **156,700 B** |
| MEV Shield (`shield`, 53 roots) | 163,790 B | 21,270 B | **185,068 B** |
| Supplied 69 roots (`baseline77`) | 191,734 B | 35,700 B | **227,442 B** |
| Complete 85-root union (`union`) | 193,142 B | 35,764 B | **228,914 B** |

Retained M33 workspace / transient scratch for the fixture transactions:

| Workflow | Retained workspace | Transient scratch |
|---|---:|---:|
| Ordinary signing | 736 + 168 B | 160 B |
| Call preimages | 772 + 436 B | 160 B |
| MEV Shield | 784 + 168 + 3,146 B | 160 B (signing init) / 3,200 B (seal) |
| RAW `VersionedOrder` | 284 + 96 B | — |

### Post-quantum and P-384 isolated footprints

Single-root `--gc-sections` `.text` + `.rodata` contribution from the shipped
Cortex-M33 hard-float archive. Every Falcon build emits **0 FPU instructions**
(pure-integer constant-time IEEE-754 arithmetic, no `libm`).

| Operation | `.text` | `.rodata` | Total | Caller scratch |
|---|---:|---:|---:|---:|
| SLH-DSA-SHAKE-128s verify | 6,728 B | 96 B | **6,824 B** | 0 B |
| SLH-DSA-SHAKE-128s keygen | 7,208 B | 96 B | **7,304 B** | 0 B |
| SLH-DSA-SHAKE-128s sign | 10,092 B | 96 B | **10,188 B** | 0 B |
| ML-DSA-44 verify | 12,248 B | 1,120 B | **13,368 B** | 6,144 B |
| ML-DSA-44 keygen | 12,296 B | 1,122 B | **13,418 B** | 5,120 B |
| ML-DSA-44 sign | 20,784 B | 1,120 B | **21,904 B** | 6,144 B |
| ML-DSA-65 keygen | 11,904 B | 1,124 B | **13,028 B** | 6,144 B |
| ML-DSA-65 verify | 12,968 B | 1,120 B | **14,088 B** | 7,168 B |
| ML-DSA-65 sign | 23,980 B | 1,120 B | **25,100 B** | 8,192 B |
| Falcon-512 verify | 9,310 B | 4,332 B | **13,642 B** | 2,048 B |
| Falcon-512 sign | 60,980 B | 8,392 B | **69,372 B** | 40,960 B |
| Falcon-512 keygen | 65,264 B | 13,960 B | **79,224 B** | 26,624 B |
| Falcon-1024 verify | 9,302 B | 4,332 B | **13,634 B** | 4,096 B |
| Falcon-1024 sign | 60,972 B | 8,392 B | **69,364 B** | 81,920 B |
| Falcon-1024 keygen | 65,300 B | 13,960 B | **79,260 B** | 53,248 B |
| NIST P-384 verify (`verify_prehash`) | 43,318 B | 696 B | **44,014 B** | 0 B |
| NIST P-384 keygen (`public_key_derive`) | 49,760 B | 528 B | **50,288 B** | 0 B |
| NIST P-384 sign (`sign_prehash`) | 64,584 B | 4,344 B | **68,928 B** | 0 B |

### QEMU instruction and stack budget

Measured across the tracked Cortex-M33 QEMU suite
(`tests/freestanding/qemu/budget-baseline.tsv`, `v0.2.0`):

| Program | Hard-float instructions | Soft-float instructions | Peak observed stack |
|---|---:|---:|---:|
| Full KAT suite (`kat_full`) | 2,353,341,933 | 2,358,023,283 | **13,936 B** (`bt_shield_transaction_inner_mldsa65_sign`) |
| Retained signing suite (`retained`) | 201,101,243 | 201,101,243 | **7,416 B** (`bt_shield_transaction_sr25519_encrypt`) |

## Recorded host and hardware captures

- **[`performance-host.json`](performance-host.json)** — Apple M5
  (`aarch64-apple-darwin`, 7 suites × 31 samples, archived spec-452 fixture,
  captured 2026-12-07, **0** Rust heap allocations across all Metal rows):

| Operation | Median |
|---|---:|
| Encode `add_stake` (generated, ×1,000) | 3.04 µs (3.0 ns / call) |
| Encode `set_weights` (generated) | 250 ns |
| Sign `add_stake` extrinsic (generated) | 11.83 µs |
| Decode `System.Account` (generated, ×1,000) | 10.92 µs |
| Decode `System.Account` (dynamic cursor, ×1,000) | 443.96 µs |
| Shield signed extrinsic | 18.58 µs |
| `sr25519` sign / verify | 94.96 µs / 211.88 µs |
| Open full metadata (sizing + init) | 1.24 ms |
| Timelock 788 weight pairs | 1.78 ms |

- **[`performance-pico2.json`](performance-pico2.json)** — physical Raspberry
  Pi Pico 2 (`RP2350`, 150 MHz DWT `CYCCNT`, GNU Arm 15.3.1, captured
  2026-12-07). Complete test firmware: 757,012 B flash, 211,088 B static SRAM,
  10,696 B peak observed stack across all 10 Shield/signing resource cases.

## Reproduce

Host benchmarks and comparator suite:

```sh
tools/verify.sh bench
tools/verify.sh bench-compare --json > docs/performance-host.json
```

Cortex-M33 linked closure measurement (supply your GNU Arm toolchain path):

```sh
tools/verify.sh release-artifacts --prefix /tmp/metal-prefix
cargo run --locked --release -p measure -- \
  --cc <arm-gnu-toolchain>/bin/arm-none-eabi-gcc --abi hard \
  --archive /tmp/metal-prefix/lib-cortex-m33-hard-float/libbittensor_metal.a \
  --include include --evidence /tmp/metal-measure
```

Pass `--abi softfp` with `lib-cortex-m33-soft-float/libbittensor_metal.a`.

Physical Pico 2 capture (requires attached Pico 2, CMake, Pico SDK, and GNU Arm
toolchain):

```sh
tools/verify.sh release-artifacts --prefix /tmp/metal-prefix
tools/verify.sh c-fixtures /tmp/metal-fixtures
cmake -S tests/freestanding -B /tmp/metal-pico2 \
  -DPICO_BOARD=pico2 \
  -DPICO_SDK_PATH="<pico-sdk>" \
  -DPICO_TOOLCHAIN_PATH="<arm-gnu-toolchain>/bin" \
  -DMETAL_ARCHIVE=/tmp/metal-prefix/lib-cortex-m33-soft-float/libbittensor_metal.a \
  -DBITTENSOR_METAL_C_FIXTURES=/tmp/metal-fixtures
cmake --build /tmp/metal-pico2
cargo run --locked --release -p pico2 -- \
  --device <serial-device> \
  --elf /tmp/metal-pico2/bittensor_metal_pico2.elf \
  --output docs/performance-pico2.json
```
