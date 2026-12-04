import { readFileSync, writeFileSync, mkdirSync } from "node:fs"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"

const [modules, input, output, contextFile] = process.argv.slice(2)
const runtimeContext = JSON.parse(readFileSync(contextFile, "utf8"))
const load = (name) => import(pathToFileURL(resolve(modules, `@polkadot-api/${name}/dist/index.js`)))
const { metadata, compact } = await load("substrate-bindings")
const { merkleizeMetadata } = await load("merkleize-metadata")
mkdirSync(output, { recursive: true })
const original = metadata.dec(readFileSync(input))
const hex = (bytes) => Buffer.from(bytes).toString("hex")
const rows = []
const proofInputs = []
for (const length of [0, 400]) {
  const baseCall = Buffer.concat([Buffer.from([0, 0]), Buffer.from(compact.enc(length)), Buffer.alloc(length, 0x80)])
  const add = (name, change = () => {}, options = {}) => {
    const decoded = structuredClone(original)
    const v = decoded.metadata.value
    const context = { call: baseCall, extension: Buffer.from([0, 0, 0, 1]), symbol: "TAO" }
    change(v, context)
    const encoded = metadata.enc(decoded)
    const merkleized = merkleizeMetadata(encoded, { decimals: 9, tokenSymbol: context.symbol })
    const digest = merkleized.digest()
    const version = Buffer.alloc(8)
    version.writeUInt32LE(runtimeContext.spec_version)
    version.writeUInt32LE(runtimeContext.transaction_version, 4)
    const genesis = Buffer.from(runtimeContext.genesis_hash, "hex")
    let implicit = Buffer.concat([version, genesis, genesis, Buffer.from([1]), digest])
    if (context.implicit) implicit = context.implicit(implicit, digest)
    const row = { name: `${name}-${length ? "hashed" : "short"}`, reviewed: context.reviewed ?? name,
      digest: hex(digest), call: hex(context.call), extension: hex(context.extension), implicit: hex(implicit),
      signing_payload: hex(Buffer.concat([context.call, context.extension, implicit])), ...options }
    const metadataFile = `metadata-${rows.length}.scale`
    writeFileSync(resolve(output, metadataFile), encoded)
    proofInputs.push({ name: row.name, metadata: metadataFile, call: row.call, extension: row.extension, implicit: row.implicit, digest: row.digest, symbol: context.symbol })
    try {
      row.proof = hex(merkleized.getProofForExtrinsicParts(context.call, context.extension, implicit))
    } catch (error) { row.producer_error = String(error) }
    rows.push(row)
  }
  const hashExtension = (v) => v.extrinsic.signedExtensions.find((x) => x.identifier === "CheckMetadataHash")
  const definition = (v, id) => v.lookup.find((x) => x.id === id)
  add("genuine", () => {}, { expected_runtime_accept: true })
  add("token-symbol", (_v, c) => { c.symbol = "EVIL" })
  add("runtime-name", (v) => {
    const version = v.pallets.find((x) => x.name === "System").constants.find((x) => x.name === "Version")
    version.value = version.value.replace(Buffer.from("node-subtensor").toString("hex"), Buffer.from("fake-subtensor").toString("hex"))
  })
  add("call-name", (v) => {
    const system = v.lookup.find((x) => x.path[0] === "frame_system" && x.path.at(-1) === "Call")
    system.def.value.find((x) => x.index === 0).name = "transfer_everything"
  })
  add("type-name", (v) => {
    const system = v.lookup.find((x) => x.path[0] === "frame_system" && x.path.at(-1) === "Call")
    system.def.value.find((x) => x.index === 0).fields[0].name = "destination"
  })
  add("call-index", (v, c) => {
    const system = v.lookup.find((x) => x.path[0] === "frame_system" && x.path.at(-1) === "Call")
    system.def.value.find((x) => x.index === 0).index = 7
    system.def.value.find((x) => x.name === "remark_with_event").index = 0
    c.call = Buffer.from(c.call)
    c.call[1] = 7
  })
  add("type-definition", (v) => {
    const system = v.lookup.find((x) => x.path[0] === "frame_system" && x.path.at(-1) === "Call")
    const next = Math.max(...v.lookup.map((x) => x.id)) + 1
    v.lookup.push({ id: next, path: [], params: [], def: { tag: "primitive", value: { tag: "i8" } }, docs: [] })
    v.lookup.push({ id: next + 1, path: [], params: [], def: { tag: "sequence", value: next }, docs: [] })
    system.def.value.find((x) => x.index === 0).fields[0].type = next + 1
  })
  add("extension-reorder", (v) => {
    const values = v.extrinsic.signedExtensions
    ;[values[3], values[4]] = [values[4], values[3]]
  })
  add("extension-repartition", (v, c) => {
    const values = v.extrinsic.signedExtensions
    const transactionVersion = values[2].additionalSigned
    values[2].additionalSigned = values[7].additionalSigned
    values[7].additionalSigned = transactionVersion
    c.implicit = (bytes) => Buffer.concat([bytes.subarray(0, 4), bytes.subarray(8, 72), bytes.subarray(4, 8), bytes.subarray(72)])
  })
  add("disabled-enabled-label", (v, c) => {
    const mode = definition(v, definition(v, hashExtension(v).type).def.value.find((x) => x.name === "mode").type)
    for (const variant of mode.def.value) variant.index ^= 1
    c.extension[3] = 0
  })
  add("wrong-some-index", (v, c) => {
    const option = definition(v, hashExtension(v).additionalSigned)
    for (const variant of option.def.value) variant.index ^= 1
    c.implicit = (bytes) => { bytes[72] = 0; return bytes }
  })
  add("disabled", (_v, c) => {
    c.extension[3] = 0
    c.implicit = (bytes) => Buffer.concat([bytes.subarray(0, 72), Buffer.from([0])])
  }, { expected_runtime_accept: true, expected_metal_reject: true })
  add("absent", (v, c) => {
    v.extrinsic.signedExtensions.pop()
    v.extrinsic.signedExtensionsByVersion[0][1].pop()
    c.extension = c.extension.subarray(0, 3)
    c.implicit = (bytes) => bytes.subarray(0, 72)
  }, { expected_metal_reject: true })
  add("duplicate", (v, c) => {
    const copy = structuredClone(hashExtension(v))
    v.extrinsic.signedExtensionsByVersion[0][1].push(v.extrinsic.signedExtensions.length)
    v.extrinsic.signedExtensions.push(copy)
    c.extension = Buffer.from([0, 0, 0, 1, 1])
    c.implicit = (bytes, digest) => Buffer.concat([bytes, Buffer.from([1]), digest])
  }, { expected_metal_reject: true })
  add("malformed-mode", (_v, c) => { c.extension[3] = 2 }, { expected_metal_reject: true })
  add("trailing-call", (_v, c) => { c.call = Buffer.concat([c.call, Buffer.from([0])]) }, { expected_metal_reject: true })
  add("trailing-extension", (_v, c) => { c.extension = Buffer.concat([c.extension, Buffer.from([0])]) }, { expected_metal_reject: true })
  add("trailing-implicit", (_v, c) => { c.implicit = (bytes) => Buffer.concat([bytes, Buffer.from([0])]) }, { expected_metal_reject: true })
}
writeFileSync(resolve(output, "vectors.json"), JSON.stringify(rows, null, 2) + "\n")
writeFileSync(resolve(output, "inputs.json"), JSON.stringify(proofInputs, null, 2) + "\n")
console.log(JSON.stringify(rows.map(({ name, producer_error }) => ({ name, producer_error })), null, 2))
