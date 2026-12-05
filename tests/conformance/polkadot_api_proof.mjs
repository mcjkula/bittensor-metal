import { execFileSync } from "node:child_process"
import { merkleizeMetadata } from "../../references/polkadot-api/packages/merkleize-metadata/dist/index.js"
import {
  compact,
  extrinsicFormat,
} from "../../references/polkadot-api/packages/substrate-bindings/dist/index.js"
import { mergeUint8 } from "../../references/polkadot-api/packages/utils/dist/index.js"

const subtensor = new URL("../../references/subtensor/", import.meta.url)
const revision = "19a6485969253ee9756bc382bac536e0fcb0b72f"
const golden = JSON.parse(execFileSync("git", [
  "show", `${revision}:sdk/python/tests/fixtures/golden.json`,
], { cwd: subtensor, maxBuffer: 16 * 1024 * 1024 }))
const vector = JSON.parse(execFileSync("git", [
  "show", `${revision}:sdk/bittensor-core/fixtures/ledger_proof_vector.json`,
], { cwd: subtensor }))
const wrapped = Buffer.from(golden.metadata.v15_hex.slice(2), "hex")
if (wrapped[0] !== 1 || (wrapped[1] & 3) !== 2)
  throw new Error("unexpected Option<OpaqueMetadata> encoding")
const metadataLength = wrapped.readUInt32LE(1) >>> 2
const metadata = wrapped.subarray(5)
if (metadata.length !== metadataLength)
  throw new Error("metadata length mismatch")

const merkleized = merkleizeMetadata(metadata, {
  decimals: 9,
  tokenSymbol: "TAO",
})
const digest = merkleized.digest()
const call = Buffer.from(vector.call_data_hex, "hex")
const extension = Buffer.from(vector.included_in_extrinsic_hex, "hex")
extension[extension.length - 1] = 1
const disabledImplicit = Buffer.from(vector.included_in_signed_data_hex, "hex")
const implicit = Buffer.concat([
  disabledImplicit.subarray(0, disabledImplicit.length - 1),
  Buffer.from([1]),
  digest,
])
const proof = merkleized.getProofForExtrinsicParts(call, extension, implicit)
const signingPayload = mergeUint8([call, extension, implicit])
if (signingPayload.length > 256)
  throw new Error("fixture unexpectedly crosses the signing-message threshold")
const account = new Uint8Array(32)
const signature = new Uint8Array(64)
const body = mergeUint8([
  extrinsicFormat.enc({ version: 4, type: "signed" }),
  new Uint8Array([0, ...account]),
  new Uint8Array([1, ...signature]),
  extension,
  call,
])
const extrinsic = mergeUint8([compact.enc(body.length), body])
const signedProof = merkleized.getProofForExtrinsic(extrinsic, implicit)
const header = Buffer.alloc(12)
header.writeUInt32LE(proof.length, 0)
header.writeUInt32LE(signingPayload.length, 4)
header.writeUInt32LE(extrinsic.length, 8)
process.stdout.write(
  Buffer.concat([
    header,
    Buffer.from(digest),
    Buffer.from(proof),
    Buffer.from(signingPayload),
    Buffer.from(extrinsic),
    Buffer.from(signedProof),
  ]),
)
