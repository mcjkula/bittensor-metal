import { readFileSync } from "node:fs"
import { metadata } from "../../references/polkadot-api/packages/substrate-bindings/dist/index.js"
import { merkleizeMetadata } from "../../references/polkadot-api/packages/merkleize-metadata/dist/index.js"

const encoded = Uint8Array.from(readFileSync(process.argv[2]))
const decoded = metadata.dec(encoded)
if (decoded.metadata.tag !== "v16") throw new Error("expected V16 source")
const source = decoded.metadata.value
const runtime = source.lookup.filter(
  (type) => type.path.join("::") === "node_subtensor_runtime::Runtime",
)
const extrinsic = source.lookup.filter(
  (type) => type.path.join("::") === "sp_runtime::generic::unchecked_extrinsic::UncheckedExtrinsic",
)
if (runtime.length !== 1 || extrinsic.length !== 1)
  throw new Error("ambiguous source runtime or extrinsic type")
const extra = extrinsic[0].params.filter((parameter) => parameter.name === "Extra")
if (extra.length !== 1 || extra[0].type === undefined)
  throw new Error("missing extrinsic Extra type")
if (source.extrinsic.version[0] !== 4)
  throw new Error("expected version-four extrinsic")
const extensionIndexes = source.extrinsic.signedExtensionsByVersion
if (extensionIndexes.length !== 1 || extensionIndexes[0][0] !== 0)
  throw new Error("unexpected transaction extension version")
const signedExtensions = extensionIndexes[0][1].map(
  (index) => source.extrinsic.signedExtensions[index],
)
if (signedExtensions.some((extension) => extension === undefined))
  throw new Error("invalid transaction extension index")

const equivalent = metadata.enc({
  magicNumber: decoded.magicNumber,
  metadata: {
    tag: "v15",
    value: {
      ...source,
      pallets: source.pallets.map((pallet) => ({
        ...pallet,
        calls: pallet.calls?.type,
        events: pallet.events?.type,
        errors: pallet.errors?.type,
      })),
      extrinsic: {
        ...source.extrinsic,
        version: 4,
        extra: extra[0].type,
        signedExtensions,
      },
      type: runtime[0].id,
    },
  },
})
const info = { decimals: 9, tokenSymbol: "TAO" }
const digest = Buffer.from(merkleizeMetadata(encoded, info).digest())
if (!digest.equals(Buffer.from(merkleizeMetadata(equivalent, info).digest())))
  throw new Error("V15/V16 RFC digest mismatch")
process.stdout.write(equivalent)
