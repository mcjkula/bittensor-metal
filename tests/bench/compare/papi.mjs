import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import {
  AccountId,
  Bytes,
  SizedBytes,
  Tuple,
  Vector,
  bool,
  decAnyMetadata,
  compact,
  str,
  u32,
  u64,
  u128,
  unifyMetadata,
} from "@polkadot-api/substrate-bindings"
import {
  getDynamicBuilder,
  getLookupFn,
} from "@polkadot-api/metadata-builders"

const samples = 31
const library = "@polkadot-api/substrate-bindings"
const root = process.env.BITTENSOR_METAL_ROOT
const metadataBytes = readFileSync(resolve(root, "metadata/subtensor.scale"))
const accountBytes = Uint8Array.from(Buffer.from(
  "0300000000000000010000000000000063c0eef17d8d03000000000000000000000000000000000000000000000000000000000000000080",
  "hex",
))
const systemAccountInputs = Array.from({ length: 1_000 }, (_, index) => {
  const value = accountBytes.slice()
  const view = new DataView(value.buffer)
  for (const [offset, number] of [
    [0, index + 3],
    [4, index + 1],
    [8, index + 2],
    [12, index + 3],
  ]) view.setUint32(offset, number, true)
  for (const [offset, number] of [
    [16, index + 4],
    [24, index + 5],
    [32, index + 6],
    [40, index + 7],
  ]) view.setBigUint64(offset, BigInt(number), true)
  return value
})
const expected = Buffer.from(
  "0702b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c010000ca9a3b00000000",
  "hex",
)
const summarize = (values) => {
  const sorted = [...values].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))
  const median = sorted[Math.floor(sorted.length / 2)]
  const deviations = values
    .map((value) => value >= median ? value - median : median - value)
    .sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))
  return {
    samples_ns: values.map(Number),
    median_ns: Number(median),
    min_ns: Number(sorted[0]),
    max_ns: Number(sorted.at(-1)),
    median_absolute_deviation_ns: Number(deviations[Math.floor(deviations.length / 2)]),
    allocator_calls: null,
    allocated_bytes: null,
  }
}

const measure = (run) => {
  const reference = run()
  if (typeof reference !== "bigint" && !Number.isSafeInteger(reference))
    throw new Error("invalid benchmark observation")
  const values = []
  for (let i = 0; i < samples; i += 1) {
    const start = process.hrtime.bigint()
    const result = run()
    const end = process.hrtime.bigint()
    if (result !== reference) throw new Error("benchmark observation changed")
    values.push(end - start)
  }
  return {
    ...summarize(values),
    observed_checksum: typeof reference === "bigint" ? String(reference) : reference,
  }
}

const same = (left, right) =>
  Array.isArray(left) && Array.isArray(right)
    ? left.length === right.length &&
      right.every((value, index) => same(left[index], value))
    : left === right


const open = () => {
  const metadata = unifyMetadata(decAnyMetadata(metadataBytes))
  const lookup = getLookupFn(metadata)
  return { metadata, lookup, builder: getDynamicBuilder(lookup) }
}

const encodeCall = (call, variation = 0) => {
  const params = {
    hotkey: "5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ",
    netuid: variation + 1,
    amount_staked: 1_000_000_000n + BigInt(variation),
  }
  return Uint8Array.from([...call.location, ...call.codec.enc(params)])
}

const encodeSetWeights = (call, variation = 0) => {
  return Uint8Array.from([
    ...call.location,
    ...call.codec.enc({
      netuid: variation + 1,
      dests: [1, 2],
      weights: [100, 200],
      version_key: BigInt(variation),
    }),
  ])
}

const opened = open()
const addStakeCall = opened.builder.buildCall("SubtensorModule", "add_stake")
const setWeightsCall = opened.builder.buildCall("SubtensorModule", "set_weights")
const actual = encodeCall(addStakeCall)
if (!Buffer.from(actual).equals(expected)) throw new Error("PAPI add_stake bytes")

const results = []
results.push({
  library,
  version: "0.20.3",
  group: "runtime",
  case: "open_metadata",
  input_bytes: metadataBytes.length,
  operations: 1,
  ...measure(() => {
    const value = open()
    const count = value.metadata.pallets.length
    if (count !== 29) throw new Error("PAPI metadata pallet count")
    return count
  }),
  output_bytes: null,
})
results.push({
  library,
  version: "0.20.3",
  group: "calls",
  case: "add_stake_1000",
  input_bytes: null,
  operations: 1_000,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < 1_000; i += 1) {
      const call = encodeCall(addStakeCall, i)
      checksum += call.length + call[0] + call.at(-1)
    }
    return checksum
  }),
  output_bytes: expected.length * 1_000,
})
const expectedSetWeights = Buffer.from(
  "070001000801000200086400c8000000000000000000",
  "hex",
)
if (!Buffer.from(encodeSetWeights(setWeightsCall)).equals(expectedSetWeights))
  throw new Error("PAPI set_weights bytes")
results.push({
  library,
  version: "0.20.3",
  group: "calls",
  case: "set_weights",
  input_bytes: null,
  operations: 64,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < 64; i += 1) {
      const call = encodeSetWeights(setWeightsCall, i)
      checksum += call.length + call[0] + call.at(-1)
    }
    return checksum
  }),
  output_bytes: expectedSetWeights.length,
})
const checksumMask = (1n << 64n) - 1n
const mixSystemAccountLeaf = (checksum, value) => {
  let mixed = (((checksum << 7n) | (checksum >> 57n)) & checksumMask) ^ (BigInt(value) & checksumMask)
  mixed = (mixed * 0x9e3779b185ebca87n) & checksumMask
  return (((mixed << 11n) | (mixed >> 53n)) & checksumMask) ^ (BigInt(value) >> 64n)
}
const expectedSystemAccountChecksum = (count) => {
  let checksum = 0x6a09e667f3bcc909n
  for (const bytes of systemAccountInputs.slice(0, count)) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    for (const offset of [0, 4, 8, 12])
      checksum = mixSystemAccountLeaf(checksum, view.getUint32(offset, true))
    for (const offset of [16, 24, 32])
      checksum = mixSystemAccountLeaf(checksum, view.getBigUint64(offset, true))
    checksum = mixSystemAccountLeaf(checksum, view.getBigUint64(40, true) | (view.getBigUint64(48, true) << 64n))
  }
  return checksum
}
const accountCodec = opened.builder.buildStorage("System", "Account").value
const decodeAccount = Tuple(accountCodec, Bytes(Infinity)).dec
const account = accountCodec.dec(systemAccountInputs[0])
if (Number(account.nonce) !== 3) throw new Error("PAPI System.Account value")
for (const [name, operations] of [
  ["system_account_100", 100],
  ["system_account_1000", 1_000],
]) {
  const expectedChecksum = expectedSystemAccountChecksum(operations)
  results.push({
    library,
    version: "0.20.3",
    group: "storage_dynamic_raw",
    case: name,
    input_bytes: accountBytes.length * operations,
    operations,
    ...measure(() => {
      let checksum = 0x6a09e667f3bcc909n
      for (let i = 0; i < operations; i += 1) {
        const [value, remaining] = decodeAccount(systemAccountInputs[i])
        if (remaining.length) throw new Error("PAPI System.Account remainder")
        for (const leaf of [value.nonce, value.consumers, value.providers, value.sufficients,
          value.data.free, value.data.reserved, value.data.frozen, value.data.flags])
          checksum = mixSystemAccountLeaf(checksum, leaf)
      }
      if (checksum !== expectedChecksum) throw new Error("PAPI System.Account observation")
      return checksum
    }),
    output_bytes: null,
  })
}
const accountKey = opened.builder.buildStorage("System", "Account").keys
const accountId = "5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ"
const encodedAccountKey = accountKey.enc(accountId)
if (encodedAccountKey.length !== 162) throw new Error("PAPI System.Account key")
const activeCodec = opened.builder.buildStorage("SubtensorModule", "Active").value
const decodeActive = Tuple(activeCodec, Bytes(Infinity)).dec
const activeBytes = Uint8Array.from([8, 1, 0])
const active = activeCodec.dec(activeBytes)
if (!same(active, [true, false])) throw new Error("PAPI Active value")
results.push({
  library,
  version: "0.20.3",
  group: "storage_dynamic",
  case: "active_1000",
  input_bytes: 3_000,
  operations: 1_000,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < 1_000; i += 1) {
      const [decoded, remaining] = decodeActive(activeBytes)
      if (remaining.length || !same(decoded, [true, false])) throw new Error("PAPI Active value")
      checksum += decoded.length
    }
    return checksum
  }),
  output_bytes: null,
})
const balancesEvent = opened.builder.buildEvent("Balances", "Endowed").codec
const balancesEventBytes = Array.from({ length: 1_000 }, (_, index) => {
  const encoded = new Uint8Array(41)
  encoded[0] = 0
  encoded.fill(0x5a, 1, 33)
  encoded[1] = index
  new DataView(encoded.buffer).setBigUint64(33, BigInt(index + 1), true)
  return encoded
})
const decodeEvent = Tuple(balancesEvent, Bytes(Infinity)).dec
const decodeBalancesEvent = (encoded) => {
  if (encoded[0] !== 0) throw new Error("PAPI Balances event variant")
  const [decoded, remaining] = decodeEvent(encoded.slice(1))
  if (remaining.length) throw new Error("PAPI Balances event remainder")
  return decoded
}
const eventAccountCodec = AccountId(42)
const expectedEventAccounts = Array.from({ length: 1_000 }, (_, index) => {
  const account = new Uint8Array(32).fill(0x5a)
  account[0] = index
  return eventAccountCodec.dec(account)
})
const endowed = decodeBalancesEvent(balancesEventBytes[0])
if (endowed.free_balance !== 1n) throw new Error("PAPI Balances event")
results.push({
  library,
  version: "0.20.3",
  group: "event_dynamic",
  case: "balances_1000",
  input_bytes: 41_000,
  operations: 1_000,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < 1_000; i += 1) {
      const decoded = decodeBalancesEvent(balancesEventBytes[i])
      if (decoded.account !== expectedEventAccounts[i] || decoded.free_balance !== BigInt(i + 1))
        throw new Error("PAPI Balances event")
      checksum += Number(decoded.free_balance)
    }
    return checksum
  }),
  output_bytes: null,
})
const nonceCodec = opened.builder.buildRuntimeCall(
  "AccountNonceApi",
  "account_nonce",
)
const nonceAccountCodec = AccountId(42)
const nonceAccountBytes = Array.from({ length: 1_000 }, (_, index) => {
  const account = new Uint8Array(32).fill(0x5a)
  account[0] = index
  return account
})
const nonceAccounts = nonceAccountBytes.map((account) => nonceAccountCodec.dec(account))
const nonceResults = Array.from({ length: 1_000 }, (_, index) => {
  const result = new Uint8Array(4)
  new DataView(result.buffer).setUint32(0, index, true)
  return result
})
const nonceArgs = nonceCodec.args.enc([nonceAccounts[0]])
if (nonceArgs.length !== 32 || nonceCodec.value.dec(nonceResults[7]) !== 7)
  throw new Error("PAPI AccountNonceApi")
results.push({
  library,
  version: "0.20.3",
  group: "runtime_api",
  case: "account_nonce_1000",
  input_bytes: 36_000,
  operations: 1_000,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < 1_000; i += 1) {
      const args = nonceCodec.args.enc([nonceAccounts[i]])
      const decoded = nonceCodec.value.dec(nonceResults[i])
      if (decoded !== i || args.length !== 32 ||
        !args.every((byte, index) => byte === nonceAccountBytes[i][index]))
        throw new Error("PAPI AccountNonceApi")
      checksum += args.length + decoded
    }
    return checksum
  }),
  output_bytes: 36_000,
})
for (const [name, codec, values, operations, observe] of [
  ["u32_roundtrip", u32, [0x12345678, 0x12345679], 100_000, (value) => value],
  ["u64_roundtrip", u64, [0x0123456789abcdefn, 0x0123456789abcdeen], 100_000, (value) => Number(value & 0xffffn)],
  ["compact_u32_roundtrip", compact, [1_000_000, 1_000_001], 100_000, (value) => value],
  ["h256_roundtrip", SizedBytes(32), [`0x${"ab".repeat(32)}`, `0x${"ac".repeat(32)}`], 100_000, (value) => parseInt(value.slice(2, 4), 16) + parseInt(value.slice(-2), 16)],
  ["string_roundtrip", str, ["Bittensor", "Bittenspr"], 20_000, (value) => value.length + value.charCodeAt(0)],
  ["tuple_roundtrip", Tuple(u32, u64, bool), [[7, 9n, true], [8, 10n, false]], 100_000, (value) => value[0] + Number(value[1]) + Number(value[2])],
  ["vec_u32_64_roundtrip", Vector(u32), [Array(64).fill(7), Array(64).fill(8)], 2_048, (value) => value[0] + value.at(-1)],
  ["vec_u32_1024_roundtrip", Vector(u32), [Array(1_024).fill(7), Array(1_024).fill(8)], 256, (value) => value[0] + value.at(-1)],
  ["vec_u32_16384_roundtrip", Vector(u32), [Array(16_384).fill(7), Array(16_384).fill(8)], 16, (value) => value[0] + value.at(-1)],
]) {
  const expected = codec.enc(values[0])
  const decode = Tuple(codec, Bytes(Infinity)).dec
  for (const value of values) {
    const [decoded, remainder] = decode(codec.enc(value))
    if (remainder.length || !same(decoded, value)) throw new Error(`PAPI ${name}`)
  }
  results.push({
    library,
    version: "0.20.3",
    group: "scale",
    case: name,
    input_bytes: expected.length,
    operations,
    ...measure(() => {
      let checksum = 0
      for (let i = 0; i < operations; i += 1) {
        const encoded = codec.enc(values[i & 1])
        const [decoded, remainder] = decode(encoded)
        if (remainder.length || !same(decoded, values[i & 1])) throw new Error(`PAPI ${name}`)
        checksum += observe(decoded)
      }
      return checksum
    }),
    output_bytes: expected.length,
  })
}

const accountIdCodec = AccountId(42)
const encodedAccountId = accountIdCodec.enc(accountId)
const decodeAccountId = Tuple(accountIdCodec, Bytes(Infinity)).dec
const [decodedAccountId, accountRemainder] = decodeAccountId(encodedAccountId)
if (accountRemainder.length || decodedAccountId !== accountId)
  throw new Error("PAPI AccountId32")
const accountIdOperations = 1_000
results.push({
  library,
  version: "0.20.3",
  group: "account_id",
  case: "decode_ss58",
  input_bytes: encodedAccountId.length,
  operations: accountIdOperations,
  ...measure(() => {
    let checksum = 0
    for (let i = 0; i < accountIdOperations; i += 1) {
      const [decoded, remainder] = decodeAccountId(encodedAccountId)
      if (remainder.length || decoded !== accountId) throw new Error("PAPI AccountId32")
      checksum += decoded.length
    }
    return checksum
  }),
  output_bytes: accountId.length,
})
for (const count of [10, 100, 1_000]) {
  results.push({
    library,
    version: "0.20.3",
    group: "batches",
    case: `account_id32_${count}`,
    input_bytes: encodedAccountId.length * count,
    operations: 1,
    ...measure(() => {
      let checksum = 0
      for (let i = 0; i < count; i += 1) {
        const [decoded, remainder] = decodeAccountId(encodedAccountId)
        if (remainder.length || decoded !== accountId) throw new Error("PAPI AccountId32 batch")
        checksum += decoded.length
      }
      return checksum
    }),
    output_bytes: null,
  })
}
const mixedCodecs = [accountIdCodec, u32, u128]
const mixedValues = [accountId, 7, 9n]
const mixedEncoded = Array.from({ length: 100 }, (_, index) =>
  mixedCodecs[index % mixedCodecs.length].enc(
    mixedValues[index % mixedValues.length],
  )
)
const mixedDecoders = mixedCodecs.map((codec) => Tuple(codec, Bytes(Infinity)).dec)
const decodeMixed = () =>
  mixedEncoded.map((bytes, index) => {
    const [decoded, remainder] = mixedDecoders[index % mixedDecoders.length](bytes)
    if (remainder.length) throw new Error("PAPI mixed trailing bytes")
    return decoded
  })
if (!same(decodeMixed(), Array.from(
  { length: 100 },
  (_, index) => mixedValues[index % mixedValues.length],
))) throw new Error("PAPI mixed batch")
results.push({
  library,
  version: "0.20.3",
  group: "batches",
  case: "mixed_100",
  input_bytes: mixedEncoded.reduce((total, bytes) => total + bytes.length, 0),
  operations: 1,
  ...measure(() => {
    const decoded = decodeMixed()
    if (decoded.length !== mixedEncoded.length ||
      !decoded.every((value, index) => same(value, mixedValues[index % mixedValues.length])))
      throw new Error("PAPI mixed batch")
    return decoded.reduce((sum, value) =>
      sum + (typeof value === "string" ? value.length : Number(value)), 0)
  }),
  output_bytes: null,
})

process.stdout.write(`${JSON.stringify(results, null, 2)}\n`)
