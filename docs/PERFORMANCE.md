# Performance

All measurements use Rust 1.100.0 `--release --locked` (`opt-level = 3`,
`lto = "fat"`, `codegen-units = 1`, `overflow-checks = true`, `panic = "abort"`).

## Cortex-M33 linked footprint

Measured with GNU Arm 15.3.1 on `thumbv8m.main-none-eabihf` and
`thumbv8m.main-none-eabi` (`-C target-cpu=cortex-m33`; both ABIs produce
byte-identical linked sizes across all seven classical closures). Totals report
allocated section bytes (`.text`, `.rodata`, and 8 B `.ARM.exidx`); caller
buffers and stack are separate.

### Classical signing closures

Post-quantum crypto and authorization encoders are link-isolated—all seven
classical closures retain **0 B** of ML-DSA-65 or Falcon code or tables.

| Profile | `.text` | `.rodata` | Total |
|---|---:|---:|---:|
| Keys (`keys`, 8 roots) | 48,714 B | 29,416 B | **78,138 B** |
| ProofValue / RAW orders (`order_raw`, 24 roots) | 117,250 B | 20,363 B | **137,621 B** |
| Ordinary signing + traversal (`ordinary`, 27 roots) | 133,634 B | 20,562 B | **154,204 B** |
| Signing + call preimages (`preimage`, 34 roots) | 135,666 B | 20,586 B | **156,260 B** |
| MEV Shield (`shield`, 53 roots) | 162,690 B | 21,186 B | **183,884 B** |
| Supplied 69 roots (`baseline77`) | 190,634 B | 35,640 B | **226,282 B** |
| Complete 85-root union (`union`) | 192,042 B | 35,704 B | **227,754 B** |

Retained M33 workspace / transient scratch for the fixture transactions:

| Workflow | Retained workspace | Transient scratch |
|---|---:|---:|
| Ordinary signing | 736 + 168 B | 160 B |
| Call preimages | 772 + 436 B | 160 B |
| MEV Shield | 784 + 168 + 3,146 B | 160 B (signing init) / 3,200 B (seal) |
| RAW `VersionedOrder` | 284 + 96 B | — |

### Post-quantum isolated footprints

Every Falcon build emits **0 FPU instructions** (pure-integer constant-time
IEEE-754 arithmetic, no `libm`).

| Operation | `.text` | `.rodata` | Total | Caller scratch |
|---|---:|---:|---:|---:|
| ML-DSA-65 keygen | 14,220 B | 1,132 B | **15,352 B** | 6,144 B |
| ML-DSA-65 sign | 16,982 B | 1,128 B | **18,110 B** | 8,192 B |
| ML-DSA-65 verify | 16,000 B | 1,128 B | **17,128 B** | 7,168 B |
| Falcon-512 verify | 9,286 B | 4,328 B | **13,614 B** | 2,048 B |
| Falcon-512 sign | 46,008 B | 20,688 B | **66,696 B** | 40,960 B |
| Falcon-512 keygen | 56,158 B | 28,304 B | **84,462 B** | 26,624 B |
| Falcon-1024 verify | 9,274 B | 4,328 B | **13,602 B** | 4,096 B |
| Falcon-1024 sign | 46,002 B | 20,688 B | **66,690 B** | 81,920 B |
| Falcon-1024 keygen | 56,188 B | 28,304 B | **84,492 B** | 53,248 B |

### QEMU instruction and stack budget

Measured across the tracked Cortex-M33 QEMU suite (`tests/freestanding/qemu/budget-baseline.tsv`):

| Program | Hard-float instructions | Soft-float instructions | Peak observed stack |
|---|---:|---:|---:|
| Full KAT suite (`kat_full`) | 2,261,611,732 | 2,266,410,032 | **13,904 B** (`bt_subtensor_mldsa65_sign`) |
| Retained signing suite (`retained`) | 200,777,227 | 200,777,227 | **7,416 B** |

## Recorded captures

- **[`performance-host.json`](performance-host.json)** — Apple M5
  (`aarch64-apple-darwin`, Rust 1.100.0, Node v26.4.0) comparing Metal against
  `subxt`, `bittensor-core`, `alloy`, `polkadot-api`, and `parity-scale-codec`
  (captured on 2026-12-07 against the archived spec-452 fixture; re-run with
  `bench-compare` for Release 499).
- **[`performance-pico2.json`](performance-pico2.json)** — physical Raspberry
  Pi Pico 2 (`RP2350`, 150 MHz DWT `CYCCNT`, GNU Arm 15.3.1, captured
  2026-12-07). Complete test firmware: 757,012 B flash, 211,088 B static SRAM,
  10,696 B peak observed stack across all 10 Shield/signing resource cases.

## Reproduce

Host benchmarks and cross-implementation comparison:

```sh
sh tools/verify.sh bench
sh tools/verify.sh bench-compare --json > docs/performance-host.json
```

Cortex-M33 linked closure measurement (requires `references/arm-gnu-toolchain`):

```sh
sh tools/verify.sh release-artifacts --prefix /tmp/metal-prefix
cargo run --locked --release -p measure -- \
  --cc references/arm-gnu-toolchain/bin/arm-none-eabi-gcc --abi hard \
  --archive /tmp/metal-prefix/lib-cortex-m33-hard-float/libbittensor_metal.a \
  --include include --evidence /tmp/metal-measure
```

Pass `--abi softfp` with `lib-cortex-m33-soft-float/libbittensor_metal.a`.

Physical Pico 2 capture (requires attached Pico 2, CMake, `references/pico-sdk`,
and `references/arm-gnu-toolchain`):

```sh
sh tools/verify.sh release-artifacts --prefix /tmp/metal-prefix
sh tools/verify.sh c-fixtures /tmp/metal-fixtures
cmake -S tests/freestanding -B /tmp/metal-pico2 \
  -DPICO_BOARD=pico2 \
  -DPICO_SDK_PATH="$PWD/references/pico-sdk" \
  -DPICO_TOOLCHAIN_PATH="$PWD/references/arm-gnu-toolchain/bin" \
  -DMETAL_ARCHIVE=/tmp/metal-prefix/lib-cortex-m33-soft-float/libbittensor_metal.a \
  -DBITTENSOR_METAL_C_FIXTURES=/tmp/metal-fixtures
cmake --build /tmp/metal-pico2
cargo run --locked --release -p pico2 -- \
  --device <serial-device> \
  --elf /tmp/metal-pico2/bittensor_metal_pico2.elf \
  --output docs/performance-pico2.json
```
